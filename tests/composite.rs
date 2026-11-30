//! `Composite` against every fixture row (routes O and P; see `tests/common/mod.rs`), and the
//! properties of its spec: one part is that part, two halves are the whole rectangle, a hole is
//! the difference, a move changes only the centroid, and a quarter turn exchanges the moments.

mod common;

use ricemath_sections::composite::Composite;
use ricemath_sections::{Error, Float, Rectangle, Section, Shape};

fn composite<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("composite", composite_of)
}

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

#[test]
fn composite_replays_the_f64_fixtures() {
    let report = composite::<f64>();
    assert_eq!((report.rows, report.error_rows), (22, 9));
    eprintln!("composite f64: {report:?}");
}

#[test]
fn composite_replays_the_f32_fixtures() {
    let report = composite::<f32>();
    assert_eq!((report.rows, report.error_rows), (22, 11));
    eprintln!("composite f32: {report:?}");
}

fn rect(width: f64, height: f64) -> Section<f64> {
    Rectangle::new(width, height).unwrap().section().unwrap()
}

/// `|got - want| <= k eps max(1, |got|, |want|)`.
fn near(got: f64, want: f64, k: f64) {
    let scale = got.abs().max(want.abs()).max(1.0);
    assert!(
        (got - want).abs() <= k * f64::EPSILON * scale,
        "{got} vs {want} (k = {k})"
    );
}

fn fields(s: &Section<f64>) -> [f64; 22] {
    [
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
    ]
}

#[test]
fn one_part_with_no_move_and_no_turn_matches_the_part() {
    let part = rect(2.0, 1.0);
    let mut c = Composite::new();
    c.add(&part, 0.0, 0.0, 0.0, 1.0).unwrap();
    let s = c.section().unwrap();
    for (got, want) in fields(&s).into_iter().zip(fields(&part)) {
        near(got, want, 4.0);
    }
    assert_eq!((s.zpx, s.zpy), (None, None));
}

fn two_halves(dx: f64, dy: f64) -> Section<f64> {
    let half = rect(3.0, 0.5);
    let mut c = Composite::new();
    c.add(&half, dx, dy, 0.0, 1.0).unwrap();
    c.add(&half, dx, dy + 0.5, 0.0, 1.0).unwrap();
    c.section().unwrap()
}

#[test]
fn two_halves_match_the_whole_rectangle() {
    let whole = rect(3.0, 1.0);
    let s = two_halves(0.0, 0.0);
    near(s.area, whole.area, 16.0);
    near(s.cx, whole.cx, 16.0);
    near(s.cy, whole.cy, 16.0);
    near(s.ixx, whole.ixx, 16.0);
    near(s.iyy, whole.iyy, 16.0);
}

#[test]
fn a_rectangular_hole_matches_the_difference() {
    let outer = rect(1.0, 2.0);
    let hole = rect(0.5, 1.0);
    let mut c = Composite::new();
    c.add(&outer, 0.0, 0.0, 0.0, 1.0).unwrap();
    c.add(&hole, 0.25, 0.5, 0.0, -1.0).unwrap();
    let s = c.section().unwrap();
    let tol = 16.0 * f64::EPSILON;
    assert!((s.area - (outer.area - hole.area)).abs() <= tol * outer.area);
    assert!((s.ixx - (outer.ixx - hole.ixx)).abs() <= tol * outer.ixx);
}

#[test]
fn a_move_of_every_part_moves_only_the_centroid() {
    let base = two_halves(0.0, 0.0);
    let moved = two_halves(16.0, -8.0);
    assert_eq!(moved.cx, base.cx + 16.0);
    assert_eq!(moved.cy, base.cy - 8.0);
    let mut got = fields(&moved);
    let mut want = fields(&base);
    got[1] = want[1];
    got[2] = want[2];
    assert_eq!(got, want);
    assert_eq!((moved.zpx, moved.zpy), (base.zpx, base.zpy));
}

#[test]
fn a_quarter_turn_exchanges_ixx_and_iyy() {
    let part = rect(3.0, 1.0);
    let mut c = Composite::new();
    c.add(&part, 0.0, 0.0, core::f64::consts::FRAC_PI_2, 1.0)
        .unwrap();
    let s = c.section().unwrap();
    near(s.ixx, part.iyy, 16.0);
    near(s.iyy, part.ixx, 16.0);
}

#[test]
fn a_refused_part_changes_nothing_and_an_outside_hole_is_out_of_range() {
    let part = rect(2.0, 1.0);
    let mut c = Composite::new();
    c.add(&part, 0.0, 0.0, 0.0, 1.0).unwrap();
    let before = c.section().unwrap();
    assert!(matches!(
        c.add(&part, f64::NAN, 0.0, 0.0, 1.0),
        Err(Error::InvalidInput { name: "dx", .. })
    ));
    assert!(matches!(
        c.add(&part, 0.0, f64::INFINITY, 0.0, 1.0),
        Err(Error::InvalidInput { name: "dy", .. })
    ));
    assert!(matches!(
        c.add(&part, 0.0, 0.0, f64::INFINITY, 1.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        c.add(&part, 0.0, 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "weight", .. })
    ));
    assert_eq!(c.section().unwrap(), before);

    let hole = rect(0.5, 0.5);
    c.add(&hole, 10.0, 0.0, 0.0, -1.0).unwrap();
    assert!(matches!(c.section(), Err(Error::OutOfRange { .. })));
}
