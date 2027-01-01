//! SVERIF-2: the crate checked against docs/sverif/dod.md at fresh oracle points
//! (`tests/sverif/generated/fresh_points.tsv`, written by `tools/sverif/fresh_points.py`) and the
//! statements of dod.md that had no test yet. The tolerances are the fixture-header checks.

pub mod common;

use common::{FIELDS, Row};
use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Composite, Ellipse, Error, Float,
    HollowCircle, HollowEllipse, HollowRectangle, IShape, Moments, Rectangle, RegularPolygon,
    Section, Semicircle, Shape, Tee, Trapezoid, Triangle, ZShape, polygon, polygon_plastic,
    principal, rotate, shift, torsion_circle, torsion_ellipse, torsion_equilateral_triangle,
    torsion_hollow_circle, torsion_rectangle, torsion_thin_wall_closed,
    torsion_thin_wall_open_approx,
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
        if EXTRA_ITEMS.contains(&row.item.as_str()) {
            continue;
        }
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

/// The rows of the fresh-point file that are not a section, torsion or plastic item (D2.12, D2.14).
const EXTRA_ITEMS: [&str; 10] = [
    "shift",
    "rotate",
    "principal",
    "channel_warping",
    "i_shape_warping",
    "annular_sector",
    "hollow_rectangle_rounded",
    "i_shape_filleted",
    "z_shape_shear_centre",
    "angle_shear_centre",
];

/// `|y - o| <= k eps scale`, or a message.
fn within(at: &str, what: &str, y: f64, o: f64, k: f64, scale: f64) -> Option<String> {
    let r = (y - o).abs() / (k * f64::EPSILON * scale);
    (r.is_nan() || r > 1.0).then(|| format!("{at} {what}: crate {y:e} oracle {o:e} ({r:.2} x tol)"))
}

/// D2.12: `shift`, `rotate` and `principal` at the 20 random moment sets of the fresh-point file
/// (route O: the S6 formulas in mpmath). Checks: shift ixx, iyy relative; ixy k eps polar;
/// rotate ixx, iyy, ixy k eps polar (the rotated moments are sums of terms of size polar);
/// principal i1 relative, i2 k eps i1, theta the fixture theta check.
#[test]
fn random_moment_sets_agree_with_s6() {
    let rows = fresh_rows("f64");
    let mut fails = Vec::new();
    let mut n = [0usize; 3];
    for (row, v) in rows
        .iter()
        .filter(|(r, _)| EXTRA_ITEMS[..3].contains(&r.item.as_str()))
    {
        let p = &row.params;
        let o = |f: &str| v[idx(f)].expect("oracle value");
        let m = Moments {
            ixx: p[0],
            iyy: p[1],
            ixy: p[2],
        };
        let k = row.k;
        let at = &row.case;
        match row.item.as_str() {
            "principal" => {
                n[2] += 1;
                let r = principal(m);
                let (i1, i2) = (o("i1"), o("i2"));
                fails.extend(within(at, "i1", r.i1, i1, k, i1));
                fails.extend(within(at, "i2", r.i2, i2, k, i1));
                let mut d = (r.theta - o("theta")).rem_euclid(core::f64::consts::PI);
                if d > core::f64::consts::FRAC_PI_2 {
                    d -= core::f64::consts::PI;
                }
                fails.extend(within(at, "theta", d, 0.0, k, 1.0 + (i1 + i2) / (i1 - i2)));
            }
            item => {
                let (r, rel) = if item == "shift" {
                    n[0] += 1;
                    (shift(m, p[3], p[4], p[5]), true)
                } else {
                    n[1] += 1;
                    (rotate(m, p[3]), false)
                };
                let polar = o("polar");
                let s = |f: &str| if rel { o(f) } else { polar };
                fails.extend(within(at, "ixx", r.ixx, o("ixx"), k, s("ixx")));
                fails.extend(within(at, "iyy", r.iyy, o("iyy"), k, s("iyy")));
                fails.extend(within(at, "ixy", r.ixy, o("ixy"), k, polar));
            }
        }
    }
    assert_eq!(n, [20, 20, 20], "moment sets per function");
    check(&fails);
}

/// D2.14 (part): Channel `shear_centre_x` and `warping_constant`, `IShape` `shear_centre_y` and
/// `warping_constant` at 3 new points each against the spec `formulas` (route O in mpmath).
/// Shear centre: k eps (|o| + depth); warping constant: relative.
#[test]
fn warping_and_shear_centre_agree_with_spec_formulas() {
    let rows = fresh_rows("f64");
    let mut fails = Vec::new();
    let mut n = 0;
    for (row, v) in rows
        .iter()
        .filter(|(r, _)| EXTRA_ITEMS[3..5].contains(&r.item.as_str()))
    {
        n += 1;
        let (p, k, at) = (&row.params, row.k, &row.case);
        let cw = v[24].expect("oracle warping constant");
        if row.item == "channel_warping" {
            let c = Channel::new(p[0], p[1], p[2], p[3]).expect("channel");
            let o = v[idx("cx")].expect("oracle shear centre");
            fails.extend(within(at, "x_sc", c.shear_centre_x(), o, k, o.abs() + p[0]));
            fails.extend(within(at, "cw", c.warping_constant(), cw, k, cw));
        } else {
            let c = IShape::new(p[0], p[1], p[2], p[3], p[4], p[5]).expect("i shape");
            let o = v[idx("cy")].expect("oracle shear centre");
            fails.extend(within(at, "y_sc", c.shear_centre_y(), o, k, o.abs() + p[0]));
            fails.extend(within(at, "cw", c.warping_constant(), cw, k, cw));
        }
    }
    assert_eq!(n, 6, "warping rows");
    check(&fails);
}

/// D2.14 (rest): `CircularSector::annular`, `HollowRectangle::rounded`,
/// `IShape::symmetric_filleted`, `ZShape::shear_centre` and `Angle::shear_centre` at 3 new
/// points each against the spec `formulas` (route O in mpmath, `spec_rows` of the generator).
/// Area, ixx, iyy: k eps relative; cx, cy: k eps times the largest length; ixy: k eps polar.
#[test]
fn spec_formula_points_agree_with_route_o() {
    let rows = fresh_rows("f64");
    let mut fails = Vec::new();
    let mut count = [0_usize; 5];
    for (row, v) in rows
        .iter()
        .filter(|(r, _)| EXTRA_ITEMS[5..].contains(&r.item.as_str()))
    {
        let (p, k, at) = (&row.params, row.k, &row.case);
        let o = |n: &str| v[idx(n)].expect("oracle value");
        let len = p[..p.len().min(4)]
            .iter()
            .fold(0.0_f64, |m, x| m.max(x.abs()));
        let i = EXTRA_ITEMS[5..]
            .iter()
            .position(|n| *n == row.item)
            .expect("item");
        count[i] += 1;
        let s = match i {
            0 => CircularSector::annular(p[0], p[1], p[2]).and_then(|c| c.section()),
            1 => HollowRectangle::rounded(p[0], p[1], p[2], p[3]).and_then(|c| c.section()),
            2 => IShape::symmetric_filleted(p[0], p[1], p[2], p[3], p[4]).and_then(|c| c.section()),
            _ => {
                let sc = if i == 3 {
                    ZShape::new(p[0], p[1], p[2], p[3]).map(|z| z.shear_centre())
                } else {
                    Angle::new(p[0], p[1], p[2]).map(|a| a.shear_centre())
                };
                match sc {
                    Ok([x, y]) => {
                        fails.extend(within(at, "x_sc", x, o("cx"), k, len));
                        fails.extend(within(at, "y_sc", y, o("cy"), k, len));
                    }
                    Err(e) => fails.push(format!("{at}: error {e}")),
                }
                continue;
            }
        };
        match s {
            Ok(s) => {
                for (what, y, scale) in [
                    ("area", s.area, o("area")),
                    ("cx", s.cx, len),
                    ("cy", s.cy, len),
                    ("ixx", s.ixx, o("ixx")),
                    ("iyy", s.iyy, o("iyy")),
                    ("ixy", s.ixy, o("ixx") + o("iyy")),
                ] {
                    fails.extend(within(at, what, y, o(what), k, scale));
                }
            }
            Err(e) => fails.push(format!("{at}: error {e}")),
        }
    }
    assert_eq!(count, [3; 5], "rows per method");
    check(&fails);
}

/// D2.11: the fresh points hold polygon and composite rows moved by 1e6 times their size; the
/// replay of `fresh_points_f64_agree_with_route_o` checks them. This test makes sure they exist.
#[test]
fn far_from_origin_points_are_present() {
    let rows = fresh_rows("f64");
    for item in ["polygon", "composite"] {
        let far = rows
            .iter()
            .filter(|(r, _)| r.item == item && r.error.is_none())
            .filter(|(r, _)| {
                // distance of the first point (polygon: first vertex; composite: first part
                // offset) over the size (polygon: x range; composite: first part width)
                let p = &r.params;
                let (dist, size) = if item == "polygon" {
                    let xs: Vec<f64> = p.iter().step_by(2).copied().collect();
                    let lo = xs.iter().copied().fold(f64::MAX, f64::min);
                    let hi = xs.iter().copied().fold(f64::MIN, f64::max);
                    (p[0].abs(), hi - lo)
                } else {
                    (p[2].abs(), p[0].abs().max(p[1].abs()))
                };
                dist > 1e5 * size
            })
            .count();
        assert!(far >= 2, "{item}: {far} far rows");
    }
}

/// D1.8: `Float` is sealed. A scratch crate with `impl Float for u8` (or a new type) must fail to
/// compile against this crate's rlib, and a control crate that only uses `Float` must compile.
#[test]
fn float_cannot_be_implemented_outside_the_crate() {
    let rlibs = profile_rlibs();
    let rlib = (rlibs.iter())
        .filter(|p| p.to_string_lossy().contains("libricemath_sections-"))
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
        .expect("libricemath_sections rlib");
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sverif_d1_8");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    // Under `cargo test --target T` the rlib is built for T, so the scratch crate must target T too.
    let tmp_parent = dir.parent().and_then(std::path::Path::parent);
    let triple = tmp_parent
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .filter(|name| name.matches('-').count() >= 2) // a target triple has 2 or more hyphens
        .map(str::to_owned);
    let build = |name: &str, src: &str| {
        let file = dir.join(format!("{name}.rs"));
        std::fs::write(&file, src).expect("write scratch source");
        let deps = rlibs.iter().filter_map(|p| p.parent());
        std::process::Command::new(&rustc)
            .args([
                "--edition=2021",
                "--crate-type=lib",
                "--emit=metadata",
                "--out-dir",
            ])
            .arg(&dir)
            .args(
                triple
                    .iter()
                    .flat_map(|t| ["--target".to_owned(), t.clone()]),
            )
            .args(deps.map(|d| format!("-Ldependency={}", d.display())))
            .arg(format!("--extern=ricemath_sections={}", rlib.display()))
            .arg(&file)
            .output()
            .expect("run rustc")
    };
    let use_float = "use ricemath_sections::Float;\n";
    let control = build(
        "control",
        &format!("{use_float}pub fn f<T: Float>(x: T) -> T {{ x + x }}"),
    );
    let err = String::from_utf8_lossy(&control.stderr);
    assert!(control.status.success(), "control crate fails: {err}");
    // u8: refused by the orphan rule (E0117) before the seal is seen; Local: refused by the seal.
    for (name, ty, why) in [
        ("impl_u8", "u8", "E0117"),
        ("impl_local", "Local", "Sealed"),
    ] {
        let derive = "#[derive(Clone, Copy, PartialEq, PartialOrd, Debug, Default)]";
        let src =
            format!("{use_float}{derive}\npub struct Local(f64);\nimpl Float for {ty} {{}}\n");
        let out = build(name, &src);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success(),
            "{name}: impl Float for {ty} compiles"
        );
        assert!(err.contains(why), "{name}: want {why}: {err}");
    }
}

/// Every rlib under the test profile: `deps` (classic layout) or `build/<pkg>/<hash>/out`
/// (build-dir layout).
fn profile_rlibs() -> Vec<std::path::PathBuf> {
    let exe = std::env::current_exe().expect("test exe");
    let deps = exe
        .ancestors()
        .find(|a| a.ends_with("deps") || a.ends_with("build"));
    let profile = deps.and_then(std::path::Path::parent).expect("profile dir");
    let mut todo = vec![profile.to_path_buf()];
    let mut rlibs = Vec::new();
    while let Some(d) = todo.pop() {
        for p in std::fs::read_dir(&d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x == "rlib") {
                rlibs.push(p);
            }
        }
    }
    rlibs
}

/// D2.1, D2.2, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D3.7 at fresh points, f64.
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
        // The polygon is not the circle: the limits add its model error to 64 eps. A box side
        // differs from the radius by at most 1 - cos(pi/n), and the area from pi by at most
        // pi x^2/6 with x = 2 pi/n (sin(x)/x >= 1 - x^2/6).
        let (pi, x) = (
            core::f64::consts::PI,
            2.0 * core::f64::consts::PI / f64::from(n),
        );
        let side = 1.0 - (x / 2.0).cos() + 64.0 * f64::EPSILON;
        for v in [s.cx, s.cy, s.c_left, s.c_right, s.c_bottom, s.c_top] {
            assert!((v - 1.0).abs() <= side, "{n}: {s:?}");
        }
        assert!(
            (s.c_left - s.c_right).abs() <= 8.0 * f64::EPSILON,
            "{n}: {s:?}"
        );
        assert!(
            (s.area - pi).abs() <= pi * x * x / 6.0 + 64.0 * f64::EPSILON * pi,
            "{n}: {}",
            s.area
        );
    }
    let odd = RegularPolygon::new(4097, 2.0_f64)
        .and_then(|p| p.section())
        .expect("valid");
    assert!(
        (odd.c_top - 2.0).abs() <= 8.0 * f64::EPSILON * 2.0,
        "{odd:?}"
    );
}

/// D7.7 (F3): the closed-form box of a `RegularPolygon` above 4096 sides (`closed_box`) against
/// a brute-force loop over the vertices, for each residue of `n mod 4` (the missed mutants
/// delete the `q = 0` and `q = 1` arms and change the `q` arithmetic).
#[test]
fn regular_polygon_closed_box_matches_vertex_loop_for_each_residue() {
    for n in 4097_u32..=4104 {
        let (mut x_max, mut y_min, mut y_max) = (f64::MIN, f64::MAX, f64::MIN);
        for k in 0..n {
            let f = f64::from(n);
            let phi = -core::f64::consts::FRAC_PI_2 - core::f64::consts::PI / f
                + 2.0 * core::f64::consts::PI * f64::from(k) / f;
            x_max = x_max.max(phi.cos());
            y_min = y_min.min(phi.sin());
            y_max = y_max.max(phi.sin());
        }
        let s = RegularPolygon::new(n, 1.0_f64)
            .and_then(|p| p.section())
            .expect("valid");
        // 16 eps: the loop and the closed form round differently (a few ulp each).
        let tol = 16.0 * f64::EPSILON;
        assert!((s.c_left - x_max).abs() <= tol, "{n}: left {s:?} {x_max}");
        assert!((s.c_right - x_max).abs() <= tol, "{n}: right {s:?}");
        assert!((s.c_bottom + y_min).abs() <= tol, "{n}: bottom {s:?}");
        assert!((s.c_top - y_max).abs() <= tol, "{n}: top {s:?}");
    }
}

/// D7.7 (F3): `polygon_batch` takes the vertex count per polygon as `len / polygons`; two
/// polygons of two vertices are `TooFewVertices { count: 2 }` (the `/` to `*` mutant gives 8).
#[test]
fn polygon_batch_counts_vertices_per_polygon() {
    let x = [0.0_f64, 1.0, 0.0, 1.0];
    let y = [0.0_f64, 0.0, 1.0, 1.0];
    let mut out = [Err(Error::ZeroArea), Err(Error::ZeroArea)];
    ricemath_sections::batch::polygon_batch(&x, &y, 2, &mut out).expect("layout is valid");
    for r in &out {
        assert!(
            matches!(r, Err(Error::TooFewVertices { count: 2 })),
            "{r:?}"
        );
    }
}

/// D7.7 (F3): `polygon_plastic` tests `a2 / 2 == 0` for the zero area. The doubled area of this
/// triangle is the smallest subnormal (4e-324 rounds to it); halved it rounds to 0, so the
/// answer is `ZeroArea` (the `/` to `*` mutant goes on).
#[test]
fn polygon_plastic_halved_subnormal_area_is_zero() {
    let r = polygon_plastic(&[[0.0_f64, 0.0], [2e-162, 0.0], [0.0, 2e-162]]);
    assert!(matches!(r, Err(Error::ZeroArea)), "{r:?}");
}

/// D3.13: f32 overflow and underflow are `OutOfRange`; f64 is finite.
#[test]
fn f32_range_is_an_error() {
    let big = Rectangle::new(1e10_f32, 1e10).and_then(|r| r.section());
    assert!(matches!(big, Err(Error::OutOfRange { .. })), "{big:?}");
    // 1e-10: an input length (f32 underflow of L^4), not a tolerance.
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

/// D3.17: theta of `principal` is in (-pi/2, pi/2] for 1000 moment sets from a fixed seed.
#[test]
fn principal_theta_range_over_1000_sets() {
    let mut state = 20_261_215_u64;
    // A linear congruential generator; a value in [-1, 1).
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let top = u32::try_from(state >> 32).expect("32 bits");
        f64::from(top) / f64::from(1_u32 << 31) - 1.0
    };
    let half_pi = core::f64::consts::FRAC_PI_2;
    for _ in 0..1000 {
        let (ixx, iyy, ixy) = (next() + 2.0, next() + 2.0, next());
        let theta = principal(Moments { ixx, iyy, ixy }).theta;
        assert!(theta > -half_pi && theta <= half_pi, "{ixx} {iyy} {ixy}");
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

/// The 19 constructors: item, input names, a valid input set. "sides" is a count, not a length.
const CTORS: &[(&str, &[&str], &[f64])] = &[
    ("rectangle", &["width", "height"], &[2.0, 3.0]),
    ("circle", &["diameter"], &[2.0]),
    ("hollow_circle", &["diameter", "thickness"], &[2.0, 0.2]),
    (
        "hollow_rectangle",
        &["width", "height", "thickness"],
        &[2.0, 3.0, 0.2],
    ),
    ("ellipse", &["width", "height"], &[2.0, 3.0]),
    (
        "hollow_ellipse",
        &["width", "height", "inner_width", "inner_height"],
        &[2.0, 3.0, 1.5, 2.5],
    ),
    (
        "triangle",
        &["base", "height", "apex_offset"],
        &[4.0, 3.0, 1.0],
    ),
    (
        "trapezoid",
        &["bottom_width", "top_width", "height"],
        &[4.0, 2.0, 3.0],
    ),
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
    (
        "angle",
        &["leg_x", "leg_y", "thickness"],
        &[0.1, 0.15, 0.01],
    ),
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
    assert_eq!(
        n("hollow_ellipse", &[2.0, 3.0, 2.0, 2.5]),
        Some("inner_width")
    );
    assert_eq!(
        n("hollow_ellipse", &[2.0, 3.0, 1.5, 3.0]),
        Some("inner_height")
    );
    assert_eq!(
        n("hollow_ellipse", &[2.0, 3.0, 2.5, 2.5]),
        Some("inner_width")
    );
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
        assert_eq!(
            n("hollow_circle", &[2.0, 1.0 * k]),
            Some("thickness"),
            "{k}"
        );
        assert_eq!(
            n("hollow_rectangle", &[2.0, 3.0, 1.0 * k]),
            Some("thickness")
        );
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
    // -1e-300: an input (a negative value next to zero), not a tolerance.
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
        assert_eq!(
            polygon(&v[..n]).err(),
            Some(Error::TooFewVertices { count: n })
        );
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
        assert!(
            matches!(polygon(&w), Err(Error::InvalidInput { .. })),
            "{bad}"
        );
        assert!(
            matches!(polygon_plastic(&w), Err(Error::InvalidInput { .. })),
            "{bad}"
        );
    }
}

fn rect(b: f64, h: f64) -> Section<f64> {
    Rectangle::new(b, h)
        .and_then(|r| r.section())
        .expect("rect")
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
        Err(e) => assert!(
            matches!(e, Error::OutOfRange { .. } | Error::ZeroArea),
            "{e:?}"
        ),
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
            p.iter()
                .enumerate()
                .map(|(i, v)| <f32 as Float>::from_f64(f(i, *v)))
                .collect()
        };
        // 1e12 and 1e-12: input scale factors, not tolerances.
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

/// D3.16: `torsion_rectangle` ends its series at aspect ratios 1, 10, 1e6 and 1e-6 (inputs,
/// not tolerances).
#[test]
fn torsion_rectangle_ends_at_any_aspect() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // 1e6 and 1e-6: input aspect ratios, not tolerances.
        let r: Vec<_> = [(1.0, 1.0), (10.0, 1.0), (1e6, 1.0), (1e-6, 1.0)]
            .iter()
            .map(|&(w, h)| torsion_rectangle(w, h))
            .collect();
        let _ = tx.send(r);
    });
    let got = rx
        .recv_timeout(core::time::Duration::from_secs(5))
        .expect("no hang");
    for r in got {
        assert!(r.expect("finite").is_finite());
    }
}

fn no_panic(label: &str, f: impl FnOnce()) -> Option<String> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f))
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
            let m = Moments {
                ixx: v,
                iyy: one,
                ixy: v,
            };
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

const EPS: f64 = f64::EPSILON;

fn s64(item: &str, p: &[f64]) -> Section<f64> {
    section::<f64>(item, p).unwrap_or_else(|e| panic!("{item} {p:?}: {e}"))
}

/// `|a - b| <= k eps scale`, with a message.
fn near(what: &str, a: f64, b: f64, k: f64, scale: f64) -> Option<String> {
    ((a - b).abs() > k * EPS * scale.abs()).then(|| {
        format!(
            "{what}: {a:e} vs {b:e} ({:.1} eps scale)",
            (a - b).abs() / (EPS * scale.abs())
        )
    })
}

fn check(fails: &[String]) {
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// D4.1: lengths times 2 scale every field by its power of 2; theta does not change.
#[test]
fn scale_by_two_for_every_item() {
    let mut f = Vec::new();
    for (item, names, p) in CTORS {
        let q: Vec<f64> = names
            .iter()
            .zip(p.iter())
            .map(|(n, v)| {
                if matches!(*n, "sides" | "half_angle") {
                    *v
                } else {
                    2.0 * v
                }
            })
            .collect();
        let (a, b) = (
            common::fields(&s64(item, p)),
            common::fields(&s64(item, &q)),
        );
        let s = s64(item, p);
        for (i, name) in FIELDS.iter().enumerate().take(24) {
            let (Some(x), Some(y)) = (a[i], b[i]) else {
                assert_eq!(a[i].is_some(), b[i].is_some(), "{item} {name}");
                continue;
            };
            let pow = match *name {
                "area" => 4.0,
                "ixx" | "iyy" | "ixy" | "polar" | "i1" | "i2" => 16.0,
                "zx_bottom" | "zx_top" | "zy_left" | "zy_right" | "zpx" | "zpy" => 8.0,
                "theta" => 1.0,
                _ => 2.0,
            };
            let scale = match *name {
                "ixy" | "i2" => s.polar * pow,
                "cx" | "cy" => (s.c_left + s.c_right + s.c_bottom + s.c_top) * 2.0,
                "theta" => 1.0,
                _ => x * pow,
            };
            f.extend(near(&format!("{item} {name}"), y, x * pow, 8.0, scale));
        }
    }
    for (name, j1, j2) in [
        ("circle", torsion_circle(2.0), torsion_circle(4.0)),
        (
            "hollow",
            torsion_hollow_circle(2.0, 0.2),
            torsion_hollow_circle(4.0, 0.4),
        ),
        (
            "ellipse",
            torsion_ellipse(2.0, 3.0),
            torsion_ellipse(4.0, 6.0),
        ),
        (
            "triangle",
            torsion_equilateral_triangle(2.0),
            torsion_equilateral_triangle(4.0),
        ),
        (
            "rectangle",
            torsion_rectangle(2.0, 3.0),
            torsion_rectangle(4.0, 6.0),
        ),
        (
            "closed",
            torsion_thin_wall_closed(1.0, &[[4.0, 0.1]]),
            torsion_thin_wall_closed(4.0, &[[8.0, 0.2]]),
        ),
        (
            "open",
            torsion_thin_wall_open_approx(&[[4.0, 0.1]]),
            torsion_thin_wall_open_approx(&[[8.0, 0.2]]),
        ),
    ] {
        let (a, b) = (j1.expect("j"), j2.expect("j"));
        f.extend(near(name, b, 16.0 * a, 8.0, 16.0 * a));
    }
    check(&f);
}

/// D4.2: the internal relations of every Section.
#[test]
fn internal_relations_of_every_section() {
    let mut f = Vec::new();
    for (item, _, p) in CTORS {
        let s = s64(item, p);
        let n = |w: &str| format!("{item} {w}");
        f.extend(near(&n("polar"), s.polar, s.ixx + s.iyy, 4.0, s.polar));
        f.extend(near(&n("i1+i2"), s.i1 + s.i2, s.polar, 8.0, s.polar));
        if s.i1 < s.i2 {
            f.push(n("i1 < i2"));
        }
        f.extend(near(&n("rx"), s.rx, (s.ixx / s.area).sqrt(), 4.0, s.rx));
        f.extend(near(&n("ry"), s.ry, (s.iyy / s.area).sqrt(), 4.0, s.ry));
        f.extend(near(
            &n("zx_bottom"),
            s.zx_bottom,
            s.ixx / s.c_bottom,
            4.0,
            s.zx_bottom,
        ));
        f.extend(near(&n("zx_top"), s.zx_top, s.ixx / s.c_top, 4.0, s.zx_top));
        f.extend(near(
            &n("zy_left"),
            s.zy_left,
            s.iyy / s.c_left,
            4.0,
            s.zy_left,
        ));
        f.extend(near(
            &n("zy_right"),
            s.zy_right,
            s.iyy / s.c_right,
            4.0,
            s.zy_right,
        ));
        let boxed: Option<(f64, f64)> = match *item {
            "rectangle" | "ellipse" | "hollow_rectangle" | "hollow_ellipse" | "angle" => {
                Some((p[0], p[1]))
            }
            "circle" | "hollow_circle" | "angle_equal" => Some((p[0], p[0])),
            "triangle" => Some((p[0].max(p[2]) - 0f64.min(p[2]), p[1])),
            "trapezoid" => Some((p[0].max(p[1]), p[2])),
            "semicircle" => Some((p[0], p[0] / 2.0)),
            "i_shape" => Some((p[1].max(p[3]), p[0])),
            "i_shape_symmetric" | "channel" | "tee" => Some((p[1], p[0])),
            _ => None,
        };
        if let Some((w, h)) = boxed {
            f.extend(near(&n("box width"), s.c_left + s.c_right, w, 4.0, w));
            f.extend(near(&n("box height"), s.c_bottom + s.c_top, h, 4.0, h));
        }
    }
    check(&f);
}

/// D4.3: a plastic modulus is at least the smaller elastic modulus.
#[test]
fn plastic_modulus_at_least_elastic() {
    for (item, _, p) in CTORS {
        let s = s64(item, p);
        if let Some(z) = s.zpx {
            assert!(
                z >= s.zx_bottom.min(s.zx_top) * (1.0 - 8.0 * EPS),
                "{item} zpx"
            );
        }
        if let Some(z) = s.zpy {
            assert!(
                z >= s.zy_left.min(s.zy_right) * (1.0 - 8.0 * EPS),
                "{item} zpy"
            );
        }
    }
}

fn moments(s: &Section<f64>) -> Moments<f64> {
    Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: s.ixy,
    }
}

/// D4.4: rotation keeps the invariants; rotating by the principal angle gives ixy = 0.
#[test]
fn rotation_invariants() {
    let mut f = Vec::new();
    for (item, _, p) in CTORS {
        let s = s64(item, p);
        let m = moments(&s);
        for a in [0.3, -1.1, 2.0] {
            let r = rotate(m, a);
            f.extend(near(
                &format!("{item} sum {a}"),
                r.ixx + r.iyy,
                s.polar,
                8.0,
                s.polar,
            ));
            let q = principal(r);
            f.extend(near(&format!("{item} i1 {a}"), q.i1, s.i1, 8.0, s.polar));
            f.extend(near(&format!("{item} i2 {a}"), q.i2, s.i2, 8.0, s.polar));
        }
        let r = rotate(m, s.theta);
        f.extend(near(
            &format!("{item} ixy at theta"),
            r.ixy,
            0.0,
            8.0,
            s.polar,
        ));
    }
    check(&f);
}

/// D4.5: two shifted halves of a Rectangle give the whole; a zero shift is the identity.
#[test]
fn parallel_axis_law() {
    let (b, h) = (2.0, 3.0);
    let (w, half) = (rect(b, h), rect(b, h / 2.0));
    let m = shift(moments(&half), half.area, 0.0, h / 4.0);
    let mut f = Vec::new();
    f.extend(near("ixx", 2.0 * m.ixx, w.ixx, 8.0, w.ixx));
    f.extend(near("iyy", 2.0 * m.iyy, w.iyy, 8.0, w.iyy));
    let t = s64("triangle", &[4.0, 3.0, 1.0]);
    let z = shift(moments(&t), t.area, 0.0, 0.0);
    assert_eq!((z.ixx, z.iyy, z.ixy), (t.ixx, t.iyy, t.ixy));
    check(&f);
}

/// D4.6: the circle relations.
#[test]
fn circle_relations() {
    let mut f = Vec::new();
    for d in [0.37, 2.0, 1e3] {
        let c = s64("circle", &[d]);
        assert_eq!((c.ixx, c.i1), (c.iyy, c.i2), "{d}");
        let e = s64("ellipse", &[d, d]);
        for (n, a, b) in [
            ("area", e.area, c.area),
            ("ixx", e.ixx, c.ixx),
            ("iyy", e.iyy, c.iyy),
        ] {
            f.extend(near(&format!("ellipse {n} {d}"), a, b, 8.0, b));
        }
        let j = torsion_circle(d).expect("j");
        f.extend(near(&format!("j {d}"), j, c.polar, 8.0, j));
        let je = torsion_ellipse(d, d).expect("je");
        f.extend(near(&format!("je {d}"), je, j, 8.0, j));
    }
    check(&f);
}

/// D4.7: a hollow shape is the outer shape minus the inner shape.
#[test]
fn hollow_is_outer_minus_inner() {
    let mut f = Vec::new();
    let (d, t) = (2.0, 0.2);
    let (h, o, i) = (
        s64("hollow_circle", &[d, t]),
        s64("circle", &[d]),
        s64("circle", &[d - 2.0 * t]),
    );
    f.extend(near("hc area", h.area, o.area - i.area, 64.0, o.area));
    f.extend(near("hc ixx", h.ixx, o.ixx - i.ixx, 64.0, o.ixx));
    let (hz, oz, iz) = (
        h.zpx.unwrap_or(0.0),
        o.zpx.unwrap_or(0.0),
        i.zpx.unwrap_or(0.0),
    );
    f.extend(near("hc zpx", hz, oz - iz, 64.0, oz));
    let (w, hh) = (2.0, 3.0);
    let r = s64("hollow_rectangle", &[w, hh, t]);
    let (ro, ri) = (rect(w, hh), rect(w - 2.0 * t, hh - 2.0 * t));
    f.extend(near("hr area", r.area, ro.area - ri.area, 64.0, ro.area));
    f.extend(near("hr ixx", r.ixx, ro.ixx - ri.ixx, 64.0, ro.ixx));
    f.extend(near("hr iyy", r.iyy, ro.iyy - ri.iyy, 64.0, ro.iyy));
    let he = s64("hollow_ellipse", &[d, d, d - 2.0 * t, d - 2.0 * t]);
    f.extend(near("he area", he.area, h.area, 64.0, o.area));
    f.extend(near("he ixx", he.ixx, h.ixx, 64.0, o.ixx));
    f.extend(near("he iyy", he.iyy, h.iyy, 64.0, o.iyy));
    check(&f);
}

/// D4.8: the degenerate equalities (the `IShape` part is `symmetric_i_equals_general_i`).
#[test]
fn degenerate_equalities() {
    let mut f = Vec::new();
    let (b, h, r) = (2.0, 3.0, 1.5);
    let cmp = |f: &mut Vec<String>, n: &str, a: &Section<f64>, c: &Section<f64>, k: f64| {
        f.extend(near(&format!("{n} area"), a.area, c.area, k, c.area));
        f.extend(near(&format!("{n} i1"), a.i1, c.i1, k, c.i1));
        f.extend(near(&format!("{n} i2"), a.i2, c.i2, k, c.i1));
    };
    cmp(
        &mut f,
        "trapezoid",
        &s64("trapezoid", &[b, b, h]),
        &rect(b, h),
        16.0,
    );
    let sq = r * core::f64::consts::SQRT_2;
    cmp(
        &mut f,
        "polygon4",
        &s64("regular_polygon", &[4.0, r]),
        &rect(sq, sq),
        16.0,
    );
    let pi2 = core::f64::consts::FRAC_PI_2;
    cmp(
        &mut f,
        "sector",
        &s64("circular_sector", &[r, pi2]),
        &s64("semicircle", &[2.0 * r]),
        64.0,
    );
    check(&f);
}

/// D4.9: segments at a and pi - a make the circle; two semicircles make a circle.
#[test]
fn complement_segments_and_semicircles() {
    let mut f = Vec::new();
    let r = 1.5;
    let c = s64("circle", &[2.0 * r]);
    for a in [0.1, 0.7, 1.2, core::f64::consts::FRAC_PI_2] {
        let s1 = s64("circular_segment", &[r, a]);
        let s2 = s64("circular_segment", &[r, core::f64::consts::PI - a]);
        f.extend(near(
            &format!("area {a}"),
            s1.area + s2.area,
            c.area,
            16.0,
            c.area,
        ));
        // iyy: both about the common axis of symmetry through the circle centre.
        f.extend(near(
            &format!("iyy {a}"),
            s1.iyy + s2.iyy,
            c.iyy,
            16.0,
            c.iyy,
        ));
    }
    let s = s64("semicircle", &[2.0 * r]);
    f.extend(near("semi area", 2.0 * s.area, c.area, 8.0, c.area));
    f.extend(near("semi iyy", 2.0 * s.iyy, c.iyy, 8.0, c.iyy));
    let flat = s.ixx + s.area * s.cy * s.cy;
    f.extend(near("semi ixx", 2.0 * flat, c.ixx, 16.0, c.ixx));
    check(&f);
}

/// D4.10: monotonic segment area and torsion bounds.
#[test]
fn monotonic_and_bounded() {
    let mut last = 0.0;
    for k in 1..=60 {
        let a = s64("circular_segment", &[1.0, f64::from(k) * 0.05]).area;
        assert!(a > last, "segment area at {k}");
        last = a;
    }
    let s = 0.3;
    let mut last = 0.0;
    for k in 1..=40 {
        let l = s * f64::from(k) * 0.5 + s;
        let j = torsion_rectangle(l, s).expect("j");
        assert!(j > last && j < l * s * s * s / 3.0, "rectangle at {l}");
        last = j;
    }
    for side in [0.1_f64, 1.0, 7.0] {
        let j = torsion_equilateral_triangle(side).expect("j");
        assert!(j < 3f64.sqrt() * side.powi(4) / 48.0, "{side}");
    }
}

/// D4.11: symmetry of torsion and of symmetric shapes.
#[test]
fn symmetry_relations() {
    let mut f = Vec::new();
    for (w, h) in [(1.0, 3.0), (0.2, 7.0), (5.0, 5.5)] {
        let (a, b) = (
            torsion_rectangle(w, h).expect("a"),
            torsion_rectangle(h, w).expect("b"),
        );
        f.extend(near(&format!("rect {w} {h}"), a, b, 4.0, a));
        let (a, b) = (
            torsion_ellipse(w, h).expect("a"),
            torsion_ellipse(h, w).expect("b"),
        );
        f.extend(near(&format!("ellipse {w} {h}"), a, b, 4.0, a));
    }
    for n in 3..=12 {
        let s = s64("regular_polygon", &[f64::from(n), 1.5]);
        f.extend(near(
            &format!("polygon {n} ixx=iyy"),
            s.ixx,
            s.iyy,
            16.0,
            s.ixx,
        ));
    }
    check(&f);
}

/// D4.11 (last part): a shape symmetric about an axis has ixy = 0 exactly.
#[test]
fn symmetric_shapes_have_exact_zero_ixy() {
    let mut f = Vec::new();
    for (item, _, p) in CTORS {
        if !matches!(
            *item,
            "angle" | "angle_equal" | "z_shape" | "triangle" | "regular_polygon"
        ) {
            let s = s64(item, p);
            if s.ixy != 0.0 {
                f.push(format!("{item}: ixy {:e} is not exactly 0", s.ixy));
            }
        }
    }
    // The three shapes of F4 in f32 as well.
    for (item, _, p) in CTORS {
        if matches!(*item, "hollow_rectangle" | "i_shape" | "i_shape_symmetric") {
            // The nearest f32 of each short decimal input is the f32 shape of F4.
            // Parse the shortest decimal text of each f64 input, so no lossy cast is needed.
            let p32: Vec<f32> = p
                .iter()
                .map(|v| {
                    v.to_string()
                        .parse::<f32>()
                        .unwrap_or_else(|e| panic!("{item} {v}: {e}"))
                })
                .collect();
            let s = section::<f32>(item, &p32).unwrap_or_else(|e| panic!("{item} {p32:?}: {e}"));
            if s.ixy != 0.0 {
                f.push(format!("{item} f32: ixy {:e} is not exactly 0", s.ixy));
            }
        }
    }
    check(&f);
}

/// D4.12: Triangle(b, h, a) mirrors Triangle(b, h, b - a).
#[test]
fn triangle_mirror() {
    let mut f = Vec::new();
    for (b, h, a) in [(4.0, 3.0, 1.0), (2.0, 5.0, -1.5), (3.0, 1.0, 4.5)] {
        let (s, t) = (s64("triangle", &[b, h, a]), s64("triangle", &[b, h, b - a]));
        f.extend(near("area", s.area, t.area, 16.0, s.area));
        f.extend(near("ixx", s.ixx, t.ixx, 16.0, s.ixx));
        f.extend(near("iyy", s.iyy, t.iyy, 16.0, s.iyy));
        f.extend(near("ixy", s.ixy, -t.ixy, 16.0, s.polar));
    }
    check(&f);
}

/// D4.13: polygon translation, order and start invariance; rectangle outline; plastic.
#[test]
fn polygon_invariants() {
    let v = [[0.0, 0.0], [3.0, 0.5], [2.5, 2.0], [0.7, 2.6], [-0.4, 1.1]];
    let base = polygon(&v).expect("p");
    let same = |f: &mut Vec<String>, n: &str, s: &Section<f64>, dx: f64, dy: f64| {
        f.extend(near(
            &format!("{n} cx"),
            s.cx,
            base.cx + dx,
            16.0,
            4.0 + dx.abs(),
        ));
        f.extend(near(
            &format!("{n} cy"),
            s.cy,
            base.cy + dy,
            16.0,
            4.0 + dy.abs(),
        ));
        f.extend(near(
            &format!("{n} area"),
            s.area,
            base.area,
            16.0,
            base.area,
        ));
        f.extend(near(&format!("{n} ixx"), s.ixx, base.ixx, 64.0, base.polar));
        f.extend(near(&format!("{n} iyy"), s.iyy, base.iyy, 64.0, base.polar));
        f.extend(near(&format!("{n} ixy"), s.ixy, base.ixy, 64.0, base.polar));
    };
    let mut f = Vec::new();
    let moved: Vec<[f64; 2]> = v.iter().map(|p| [p[0] + 1.25, p[1] - 0.5]).collect();
    same(&mut f, "moved", &polygon(&moved).expect("m"), 1.25, -0.5);
    let rev: Vec<[f64; 2]> = v.iter().rev().copied().collect();
    same(&mut f, "reversed", &polygon(&rev).expect("r"), 0.0, 0.0);
    let mut rot = v.to_vec();
    rot.rotate_left(2);
    same(&mut f, "start", &polygon(&rot).expect("s"), 0.0, 0.0);
    let (b, h) = (2.0, 3.0);
    let out = [[0.0, 0.0], [b, 0.0], [b, h], [0.0, h]];
    let (p, r) = (polygon(&out).expect("o"), rect(b, h));
    for (n, x, y) in [
        ("area", p.area, r.area),
        ("ixx", p.ixx, r.ixx),
        ("iyy", p.iyy, r.iyy),
    ] {
        f.extend(near(&format!("outline {n}"), x, y, 8.0, y));
    }
    let pl = polygon_plastic(&out).expect("pl");
    f.extend(near("zpx", pl.zpx, b * h * h / 4.0, 8.0, b * h * h / 4.0));
    f.extend(near("zpy", pl.zpy, h * b * b / 4.0, 8.0, h * b * b / 4.0));
    f.extend(near("x_pna", pl.x_pna, b / 2.0, 8.0, b));
    f.extend(near("y_pna", pl.y_pna, h / 2.0, 8.0, h));
    check(&f);
}

/// D4.14: one part is the part; two halves give the whole; w and -w cancel.
#[test]
fn composite_properties() {
    let t = s64("triangle", &[4.0, 3.0, 1.0]);
    let mut c = Composite::new();
    c.add(&t, 0.0, 0.0, 0.0, 1.0).expect("add");
    let one = c.section().expect("one");
    assert!(one.zpx.is_none() && one.zpy.is_none());
    let mut f = Vec::new();
    for (n, a, b) in [
        ("area", one.area, t.area),
        ("ixx", one.ixx, t.ixx),
        ("ixy", one.ixy, t.ixy),
    ] {
        f.extend(near(&format!("one {n}"), a, b, 8.0, t.polar.max(t.area)));
    }
    let (b, h) = (2.0, 3.0);
    let half = rect(b, h / 2.0);
    let mut c = Composite::new();
    c.add(&half, 0.0, 0.0, 0.0, 1.0).expect("a");
    c.add(&half, 0.0, h / 2.0, 0.0, 1.0).expect("b");
    let (two, w) = (c.section().expect("two"), rect(b, h));
    for (n, a, b) in [
        ("area", two.area, w.area),
        ("ixx", two.ixx, w.ixx),
        ("iyy", two.iyy, w.iyy),
    ] {
        f.extend(near(&format!("halves {n}"), a, b, 16.0, b));
    }
    let mut c = Composite::new();
    c.add(&t, 0.5, 0.5, 0.3, 2.5).expect("w");
    c.add(&t, 0.5, 0.5, 0.3, -2.5).expect("-w");
    assert_eq!(c.section().err(), Some(Error::ZeroArea));
    check(&f);
}

/// D4.15: thin-wall torsion closed forms and additivity.
#[test]
fn thin_wall_properties() {
    let mut f = Vec::new();
    let pi = core::f64::consts::PI;
    for (r, t) in [(1.0, 0.05), (0.3, 0.01)] {
        let j = torsion_thin_wall_closed(pi * r * r, &[[2.0 * pi * r, t]]).expect("j");
        let want = 2.0 * pi * r * r * r * t;
        f.extend(near(&format!("closed {r}"), j, want, 8.0, want));
    }
    let (a, b) = ([3.0, 0.1], [1.5, 0.04]);
    let ja = torsion_thin_wall_open_approx(&[a]).expect("a");
    let jb = torsion_thin_wall_open_approx(&[b]).expect("b");
    let jab = torsion_thin_wall_open_approx(&[a, b]).expect("ab");
    let want = a[0] * a[1] * a[1] * a[1] / 3.0;
    f.extend(near("open", ja, want, 4.0, want));
    f.extend(near("additive", jab, ja + jb, 4.0, jab));
    check(&f);
}

/// D4.16: Channel and Tee are sums of rectangles.
#[test]
fn channel_and_tee_are_rectangle_sums() {
    let (d, bf, tf, tw) = (0.3, 0.12, 0.02, 0.01);
    let mut f = Vec::new();
    // Rectangles as (width, height, centre y); ixx about the centroid of the sum.
    let sum = |parts: &[(f64, f64, f64)]| {
        let area: f64 = parts.iter().map(|p| p.0 * p.1).sum();
        let yc = parts.iter().map(|p| p.0 * p.1 * p.2).sum::<f64>() / area;
        let ixx: f64 = parts
            .iter()
            .map(|p| p.0 * p.1.powi(3) / 12.0 + p.0 * p.1 * (p.2 - yc).powi(2))
            .sum();
        (area, ixx)
    };
    let c = s64("channel", &[d, bf, tf, tw]);
    let (a, i) = sum(&[
        (bf, tf, tf / 2.0),
        (bf, tf, d - tf / 2.0),
        (tw, d - 2.0 * tf, d / 2.0),
    ]);
    f.extend(near(
        "channel area",
        c.area,
        2.0 * bf * tf + tw * (d - 2.0 * tf),
        8.0,
        c.area,
    ));
    f.extend(near("channel area sum", c.area, a, 8.0, a));
    f.extend(near("channel ixx", c.ixx, i, 16.0, i));
    let t = s64("tee", &[d, bf, tf, tw]);
    let (a, i) = sum(&[(bf, tf, d - tf / 2.0), (tw, d - tf, (d - tf) / 2.0)]);
    f.extend(near(
        "tee area",
        t.area,
        bf * tf + tw * (d - tf),
        8.0,
        t.area,
    ));
    f.extend(near("tee area sum", t.area, a, 8.0, a));
    f.extend(near("tee ixx", t.ixx, i, 16.0, i));
    check(&f);
}

/// D4.17: every standard shape has its box corner at the origin.
#[test]
fn box_corner_at_origin() {
    let mut f = Vec::new();
    for (item, _, p) in CTORS {
        let s = s64(item, p);
        let scale = s.c_left + s.c_right + s.c_bottom + s.c_top;
        f.extend(near(&format!("{item} x"), s.cx - s.c_left, 0.0, 4.0, scale));
        f.extend(near(
            &format!("{item} y"),
            s.cy - s.c_bottom,
            0.0,
            4.0,
            scale,
        ));
    }
    check(&f);
}

/// D4.18: warping constants are positive and scale by 64 when all lengths double.
#[test]
fn warping_constants_scale_by_64() {
    let (d, bf, tf, tw) = (0.3, 0.12, 0.02, 0.01);
    let w = |k: f64| {
        [
            IShape::new(d * k, bf * k, tf * k, 0.8 * bf * k, 1.2 * tf * k, tw * k)
                .expect("i")
                .warping_constant(),
            Channel::new(d * k, bf * k, tf * k, tw * k)
                .expect("c")
                .warping_constant(),
            ZShape::new(d * k, bf * k, tf * k, tw * k)
                .expect("z")
                .warping_constant(),
        ]
    };
    let (a, b) = (w(1.0), w(2.0));
    let mut f = Vec::new();
    for i in 0..3 {
        assert!(a[i] > 0.0, "{i}: {}", a[i]);
        f.extend(near(
            &format!("warping {i}"),
            b[i],
            64.0 * a[i],
            8.0,
            64.0 * a[i],
        ));
    }
    check(&f);
}

#[path = "sverif/recheck.rs"]
mod recheck;
