//! Shared code of `plain_api_unchanged.rs` and `plain_api_write.rs`: reads the public signatures from
//! `src/` and `capi/include/ricemath_sections.h` and computes the result bits of the scalar functions.
use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Ellipse, Float, HollowCircle,
    HollowEllipse, HollowRectangle, IShape, Moments, Rectangle, RegularPolygon, Section,
    Semicircle, Shape, Tee, Trapezoid, Triangle, principal, rotate, shift, torsion_circle,
    torsion_ellipse, torsion_equilateral_triangle, torsion_hollow_circle, torsion_rectangle,
};
use std::fs;
use std::path::Path;

/// The command that writes the data again.
pub(crate) const WRITE_COMMAND: &str =
    "cargo test --offline --locked --test plain_api_write -- --ignored --nocapture";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn squash(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("( ", "(")
        .replace(", )", ")")
        .replace(",)", ")")
}

/// Lines `sig<TAB>file::impl::name<TAB>signature` of every `pub fn` of `src/`.
pub(crate) fn rust_signatures() -> Vec<String> {
    let mut files = Vec::new();
    collect(&root().join("src"), &mut files);
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(root().join("src"))
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let text = fs::read_to_string(&path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let mut owner = String::new();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.starts_with("impl") || line.starts_with("pub trait") {
                owner = squash(line.trim_end_matches('{'));
            } else if line.starts_with("pub struct") || line.starts_with("pub enum") {
                owner.clear();
            }
            let t = line.trim_start();
            if t.starts_with("pub fn ") || t.starts_with("pub const fn ") {
                let mut sig = String::new();
                while i < lines.len() {
                    let part = lines[i].trim();
                    sig.push(' ');
                    sig.push_str(part);
                    if part.ends_with('{') || part.ends_with(';') {
                        break;
                    }
                    i += 1;
                }
                let sig = squash(sig.trim_end_matches(['{', ';']).trim_end());
                let name = sig
                    .split("fn ")
                    .nth(1)
                    .and_then(|s| s.split(['(', '<']).next())
                    .unwrap_or("?");
                out.push(format!("sig\t{rel}::{owner}::{name}\t{sig}"));
            }
            i += 1;
        }
    }
    out
}

fn collect(dir: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect(&p, files);
        } else if p.extension().is_some_and(|e| e == "rs") {
            files.push(p);
        }
    }
}

/// Lines `capi<TAB>name<TAB>declaration` of every function of the C header.
pub(crate) fn header_functions() -> Vec<String> {
    let text =
        fs::read_to_string(root().join("capi/include/ricemath_sections.h")).unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if l.ends_with(");")
            && l.contains('(')
            && !l.starts_with("typedef")
            && !l.starts_with('#')
            && !l.starts_with("//")
            && !l.starts_with('*')
        {
            let head = l.split('(').next().unwrap_or("");
            let name = head
                .split_whitespace()
                .last()
                .unwrap_or("?")
                .trim_start_matches('*');
            out.push(format!("capi\t{name}\t{}", squash(l)));
        }
    }
    out
}

fn bits<T: Float>(ty: &str, v: T) -> String {
    if ty == "f32" {
        // Widening and converting back preserves each f32 result exactly.
        format!("{:08x}", <f32 as Float>::from_f64(v.to_f64()).to_bits())
    } else {
        format!("{:016x}", v.to_f64().to_bits())
    }
}

fn section_bits<T: Float>(ty: &str, r: Result<Section<T>, ricemath_sections::Error>) -> String {
    let Ok(s) = r else { return "error".into() };
    let v = [
        s.area,
        s.cx,
        s.cy,
        s.ixx,
        s.iyy,
        s.ixy,
        s.polar,
        s.i1,
        s.i2,
        s.theta,
        s.rx,
        s.ry,
        s.r1,
        s.r2,
        s.c_left,
        s.c_right,
        s.c_bottom,
        s.c_top,
        s.zx_bottom,
        s.zx_top,
        s.zy_left,
        s.zy_right,
    ];
    let mut parts: Vec<String> = v.iter().map(|&x| bits(ty, x)).collect();
    for o in [s.zpx, s.zpy] {
        parts.push(o.map_or("none".into(), |x| bits(ty, x)));
    }
    parts.join(" ")
}

fn scalar_bits<T: Float>(ty: &str, r: Result<T, ricemath_sections::Error>) -> String {
    r.map_or("error".into(), |x| bits(ty, x))
}

type Points = &'static [&'static [f64]];

fn push_case<T: Float>(
    out: &mut Vec<String>,
    ty: &str,
    name: &str,
    pts: Points,
    g: &dyn Fn(&[T]) -> String,
) {
    for p in pts {
        let v: Vec<T> = p.iter().map(|&x| T::from_f64(x)).collect();
        let point = p
            .iter()
            .map(|x| format!("{x:?}"))
            .collect::<Vec<_>>()
            .join(" ");
        out.push(format!("res	{name}	{ty}	{point}	{}", g(&v)));
    }
}

fn run_shapes<T: Float>(ty: &str, out: &mut Vec<String>) {
    run_round_and_box_shapes::<T>(ty, out);
    run_straight_and_circular_shapes::<T>(ty, out);
    run_flanged_shapes::<T>(ty, out);
}

fn run_round_and_box_shapes<T: Float>(ty: &str, out: &mut Vec<String>) {
    let mut push =
        |name: &str, pts: Points, g: &dyn Fn(&[T]) -> String| push_case::<T>(out, ty, name, pts, g);
    let s = section_bits::<T>;
    push(
        "Rectangle::new",
        &[&[2.0, 3.0], &[0.5, 7.25], &[120.0, 40.5]],
        &|a| s(ty, Rectangle::new(a[0], a[1]).and_then(|x| x.section())),
    );
    push("Circle::new", &[&[2.0], &[0.75], &[310.0]], &|a| {
        s(ty, Circle::new(a[0]).and_then(|x| x.section()))
    });
    push(
        "HollowCircle::new",
        &[&[10.0, 1.0], &[3.5, 0.25], &[220.0, 12.5]],
        &|a| s(ty, HollowCircle::new(a[0], a[1]).and_then(|x| x.section())),
    );
    push(
        "Ellipse::new",
        &[&[4.0, 2.0], &[1.5, 6.5], &[90.0, 33.0]],
        &|a| s(ty, Ellipse::new(a[0], a[1]).and_then(|x| x.section())),
    );
    push(
        "HollowEllipse::new",
        &[
            &[10.0, 6.0, 8.0, 4.0],
            &[3.0, 5.0, 2.0, 3.5],
            &[80.0, 50.0, 70.0, 40.0],
        ],
        &|a| {
            s(
                ty,
                HollowEllipse::new(a[0], a[1], a[2], a[3]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "HollowRectangle::new",
        &[&[10.0, 6.0, 1.0], &[3.5, 8.0, 0.4], &[100.0, 60.0, 5.5]],
        &|a| {
            s(
                ty,
                HollowRectangle::new(a[0], a[1], a[2]).and_then(|x| x.section()),
            )
        },
    );
}

fn run_straight_and_circular_shapes<T: Float>(ty: &str, out: &mut Vec<String>) {
    let mut push =
        |name: &str, pts: Points, g: &dyn Fn(&[T]) -> String| push_case::<T>(out, ty, name, pts, g);
    let s = section_bits::<T>;
    push(
        "Triangle::new",
        &[&[4.0, 3.0, 1.0], &[2.5, 7.0, 0.5], &[60.0, 45.0, 20.0]],
        &|a| {
            s(
                ty,
                Triangle::new(a[0], a[1], a[2]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "Trapezoid::new",
        &[&[6.0, 4.0, 3.0], &[2.0, 5.5, 4.5], &[80.0, 30.0, 25.0]],
        &|a| {
            s(
                ty,
                Trapezoid::new(a[0], a[1], a[2]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "RegularPolygon::new",
        &[&[6.0, 2.0], &[5.0, 3.5], &[8.0, 40.0]],
        &|a| {
            let n = (0..=64_u32)
                // The point stores an exact integer; preserve exact matching without rounding.
                .find(|&k| f64::from(k).to_bits() == a[0].to_f64().to_bits())
                .unwrap_or(0);
            s(ty, RegularPolygon::new(n, a[1]).and_then(|x| x.section()))
        },
    );
    push(
        "CircularSector::new",
        &[&[2.0, 0.5], &[5.0, 1.0], &[30.0, 1.4]],
        &|a| {
            s(
                ty,
                CircularSector::new(a[0], a[1]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "CircularSegment::new",
        &[&[2.0, 0.5], &[5.0, 1.0], &[30.0, 1.4]],
        &|a| {
            s(
                ty,
                CircularSegment::new(a[0], a[1]).and_then(|x| x.section()),
            )
        },
    );
    push("Semicircle::new", &[&[2.0], &[7.5], &[64.0]], &|a| {
        s(ty, Semicircle::new(a[0]).and_then(|x| x.section()))
    });
}

fn run_flanged_shapes<T: Float>(ty: &str, out: &mut Vec<String>) {
    let mut push =
        |name: &str, pts: Points, g: &dyn Fn(&[T]) -> String| push_case::<T>(out, ty, name, pts, g);
    let s = section_bits::<T>;
    push(
        "IShape::symmetric",
        &[
            &[10.0, 5.0, 0.8, 0.5],
            &[30.0, 12.0, 1.5, 0.9],
            &[200.0, 100.0, 8.0, 5.5],
        ],
        &|a| {
            s(
                ty,
                IShape::symmetric(a[0], a[1], a[2], a[3]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "IShape::new",
        &[
            &[10.0, 5.0, 0.8, 4.0, 0.6, 0.5],
            &[30.0, 12.0, 1.5, 9.0, 1.2, 0.9],
            &[200.0, 100.0, 8.0, 80.0, 6.0, 5.5],
        ],
        &|a| {
            s(
                ty,
                IShape::new(a[0], a[1], a[2], a[3], a[4], a[5]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "Angle::equal",
        &[&[4.0, 0.5], &[6.5, 0.75], &[100.0, 10.0]],
        &|a| s(ty, Angle::equal(a[0], a[1]).and_then(|x| x.section())),
    );
    push(
        "Angle::new",
        &[&[4.0, 3.0, 0.5], &[6.5, 4.0, 0.75], &[100.0, 65.0, 8.0]],
        &|a| s(ty, Angle::new(a[0], a[1], a[2]).and_then(|x| x.section())),
    );
    push(
        "Tee::new",
        &[
            &[6.0, 4.0, 0.5, 0.4],
            &[10.0, 8.0, 1.0, 0.7],
            &[150.0, 100.0, 12.0, 8.0],
        ],
        &|a| {
            s(
                ty,
                Tee::new(a[0], a[1], a[2], a[3]).and_then(|x| x.section()),
            )
        },
    );
    push(
        "Channel::new",
        &[
            &[8.0, 3.0, 0.5, 0.4],
            &[12.0, 4.0, 0.8, 0.5],
            &[200.0, 75.0, 11.0, 8.0],
        ],
        &|a| {
            s(
                ty,
                Channel::new(a[0], a[1], a[2], a[3]).and_then(|x| x.section()),
            )
        },
    );
}

fn run_torsion<T: Float>(ty: &str, out: &mut Vec<String>) {
    let mut push =
        |name: &str, pts: Points, g: &dyn Fn(&[T]) -> String| push_case::<T>(out, ty, name, pts, g);
    push("torsion_circle", &[&[2.0], &[0.75], &[310.0]], &|a| {
        scalar_bits(ty, torsion_circle(a[0]))
    });
    push(
        "torsion_equilateral_triangle",
        &[&[2.0], &[0.75], &[310.0]],
        &|a| scalar_bits(ty, torsion_equilateral_triangle(a[0])),
    );
    push(
        "torsion_hollow_circle",
        &[&[10.0, 1.0], &[3.5, 0.25], &[220.0, 12.5]],
        &|a| scalar_bits(ty, torsion_hollow_circle(a[0], a[1])),
    );
    push(
        "torsion_ellipse",
        &[&[4.0, 2.0], &[1.5, 6.5], &[90.0, 33.0]],
        &|a| scalar_bits(ty, torsion_ellipse(a[0], a[1])),
    );
    push(
        "torsion_rectangle",
        &[&[2.0, 3.0], &[0.5, 7.25], &[120.0, 40.5]],
        &|a| scalar_bits(ty, torsion_rectangle(a[0], a[1])),
    );
}

fn run_moments<T: Float>(ty: &str, out: &mut Vec<String>) {
    let mut push =
        |name: &str, pts: Points, g: &dyn Fn(&[T]) -> String| push_case::<T>(out, ty, name, pts, g);
    let m = |a: &[T]| Moments {
        ixx: a[0],
        iyy: a[1],
        ixy: a[2],
    };
    let mb = |m: Moments<T>| {
        [m.ixx, m.iyy, m.ixy]
            .iter()
            .map(|&x| bits(ty, x))
            .collect::<Vec<_>>()
            .join(" ")
    };
    push(
        "shift",
        &[
            &[10.0, 20.0, 3.0, 2.0, 1.0, 0.5],
            &[1.5, 0.5, -0.25, 7.0, -3.0, 4.0],
            &[900.0, 400.0, 120.0, 55.0, 12.0, -9.0],
        ],
        &|a| mb(shift(m(a), a[3], a[4], a[5])),
    );
    push(
        "rotate",
        &[
            &[10.0, 20.0, 3.0, 0.3],
            &[1.5, 0.5, -0.25, 1.1],
            &[900.0, 400.0, 120.0, -0.7],
        ],
        &|a| mb(rotate(m(a), a[3])),
    );
    push(
        "principal",
        &[
            &[10.0, 20.0, 3.0],
            &[1.5, 0.5, -0.25],
            &[900.0, 400.0, 120.0],
        ],
        &|a| {
            let p = principal(m(a));
            [p.i1, p.i2, p.theta]
                .iter()
                .map(|&x| bits(ty, x))
                .collect::<Vec<_>>()
                .join(" ")
        },
    );
}

/// Lines `res<TAB>name<TAB>type<TAB>point<TAB>result bits`.
pub(crate) fn results() -> Vec<String> {
    let mut out = Vec::new();
    run_shapes::<f64>("f64", &mut out);
    run_torsion::<f64>("f64", &mut out);
    run_moments::<f64>("f64", &mut out);
    run_shapes::<f32>("f32", &mut out);
    run_torsion::<f32>("f32", &mut out);
    run_moments::<f32>("f32", &mut out);
    out
}

/// The whole text of `tests/data/plain_api.txt`.
pub(crate) fn render() -> String {
    let mut text = format!(
        "# Pinned plain API. Written by: {WRITE_COMMAND}\n# Lines: kind, key, payload (tab separated).\n"
    );
    for line in rust_signatures()
        .into_iter()
        .chain(header_functions())
        .chain(results())
    {
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// The pinned key of a data line (all fields but the last) and its payload.
pub(crate) fn key_of(line: &str) -> (&str, &str) {
    let cut = line.rfind('\t').unwrap_or(line.len());
    (&line[..cut], &line[cut..])
}

/// Number of pinned lines now; each test crate calls it so that no helper is unused in one of them.
pub(crate) fn line_count() -> usize {
    render().lines().filter(|l| !key_of(l).0.is_empty()).count()
        + results().len()
        + header_functions().len()
}
