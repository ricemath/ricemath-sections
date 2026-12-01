//! `Channel` and `Tee` against every fixture row (routes O and P), and the property that the
//! parts give the whole.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::channel_tee::{Channel, Tee};
use ricemath_sections::{Float, Moments, Rectangle, Shape, shift};

fn channel<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("channel", |p| {
        Channel::new(p[0], p[1], p[2], p[3])?.section()
    })
}

fn tee<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("tee", |p| Tee::new(p[0], p[1], p[2], p[3])?.section())
}

#[test]
fn channel_replays_the_f64_fixtures() {
    let report = channel::<f64>();
    assert_eq!((report.rows, report.error_rows), (30, 20));
    eprintln!("channel f64: {report:?}");
}

#[test]
fn channel_replays_the_f32_fixtures() {
    let report = channel::<f32>();
    assert_eq!((report.rows, report.error_rows), (30, 22));
    eprintln!("channel f32: {report:?}");
}

#[test]
fn tee_replays_the_f64_fixtures() {
    let report = tee::<f64>();
    assert_eq!((report.rows, report.error_rows), (30, 20));
    eprintln!("tee f64: {report:?}");
}

#[test]
fn tee_replays_the_f32_fixtures() {
    let report = tee::<f32>();
    assert_eq!((report.rows, report.error_rows), (30, 22));
    eprintln!("tee f32: {report:?}");
}

fn rect(w: f64, h: f64) -> (Moments<f64>, f64) {
    let s = Rectangle::new(w, h).unwrap().section().unwrap();
    (
        Moments {
            ixx: s.ixx,
            iyy: s.iyy,
            ixy: s.ixy,
        },
        s.area,
    )
}

const CASES: [(f64, f64, f64, f64); 3] = [
    (10.0, 4.0, 1.0, 0.5),
    (3.7, 2.1, 0.3, 0.2),
    (250.0, 80.0, 12.0, 7.0),
];

#[test]
fn channel_parts_give_the_whole() {
    let eps = f64::EPSILON;
    for (d, bf, tf, tw) in CASES {
        let s = Channel::new(d, bf, tf, tw).unwrap().section().unwrap();
        let area = 2.0 * bf * tf + tw * (d - 2.0 * tf);
        assert!((s.area - area).abs() <= 16.0 * eps * area);
        assert!((s.cy - d / 2.0).abs() <= 8.0 * eps * d);
        let parts = [
            (rect(bf, tf), bf / 2.0, tf / 2.0),
            (rect(bf, tf), bf / 2.0, d - tf / 2.0),
            (rect(tw, d - 2.0 * tf), tw / 2.0, d / 2.0),
        ];
        let mut ixx = 0.0;
        for ((m, a), px, py) in parts {
            ixx += shift(m, a, s.cx - px, s.cy - py).ixx;
        }
        assert!((ixx - s.ixx).abs() <= 16.0 * eps * s.ixx);
    }
}

#[test]
fn tee_parts_give_the_whole() {
    let eps = f64::EPSILON;
    for (d, bf, tf, tw) in CASES {
        let s = Tee::new(d, bf, tf, tw).unwrap().section().unwrap();
        let area = bf * tf + tw * (d - tf);
        assert!((s.area - area).abs() <= 16.0 * eps * area);
        assert!((s.cx - bf / 2.0).abs() <= 8.0 * eps * bf);
        let parts = [
            (rect(bf, tf), bf / 2.0, d - tf / 2.0),
            (rect(tw, d - tf), bf / 2.0, (d - tf) / 2.0),
        ];
        let (mut ixx, mut iyy) = (0.0, 0.0);
        for ((m, a), px, py) in parts {
            let t = shift(m, a, s.cx - px, s.cy - py);
            ixx += t.ixx;
            iyy += t.iyy;
        }
        assert!((ixx - s.ixx).abs() <= 16.0 * eps * s.ixx);
        assert!((iyy - s.iyy).abs() <= 16.0 * eps * s.iyy);
    }
}
