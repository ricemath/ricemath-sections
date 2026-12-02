//! Given angle and Z dimensions, verify thin-wall centres and sixth-power warping scaling.

use ricemath_sections::angle_z::{Angle, ZShape};
use ricemath_sections::{Float, Shape};

fn close<T: Float>(actual: T, expected: T, scale: T, k: T) {
    assert!(
        (actual - expected).abs() <= k * T::EPSILON * scale,
        "actual={actual:?}, expected={expected:?}, scale={scale:?}, k={k:?}"
    );
}

fn properties<T: Float>() {
    for (d, bf, tf, tw) in [
        (8.0, 3.0, 0.5, 0.25),
        (0.7, 0.2, 0.001, 0.002),
        (2.0, 4.0, 0.99, 3.9),
        (100.0, 0.01, 0.0001, 0.00001),
    ] {
        let [d, bf, tf, tw] = [d, bf, tf, tw].map(T::from_f64);
        let z = ZShape::new(d, bf, tf, tw).unwrap();
        let s = z.section().unwrap();
        let [x, y] = z.shear_centre();
        let k = T::from_f64(32.0);
        close(x, s.cx, bf + d, k);
        close(y, s.cy, bf + d, k);
        let cw = z.warping_constant();
        assert!(cw > T::ZERO);
        let twice = ZShape::new(d * T::TWO, bf * T::TWO, tf * T::TWO, tw * T::TWO).unwrap();
        close(
            twice.warping_constant(),
            cw * T::from_f64(64.0),
            cw * T::from_f64(64.0),
            k,
        );
        let angle = Angle::new(bf, d, tf).unwrap();
        let [x, y] = angle.shear_centre();
        close(x, tf * T::HALF, bf + d, k);
        close(y, tf * T::HALF, bf + d, k);
    }
}

fn replay<T: Float>(kind: &str) {
    let data = include_str!("data/z_warping.tsv");
    assert!(
        data.contains(
            "# bounds: |cw-o| <= k eps |o|; |centre-o| <= k eps (bf+d); eps=2^-52 or 2^-23"
        )
    );
    let mut counts = [0, 0];
    for row in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 11, "{row}");
        if fields[0] != kind {
            continue;
        }
        let value = |i: usize| T::from_f64(fields[i].parse().unwrap());
        let [d, bf, tf, tw] = [3, 4, 5, 6].map(value);
        let k = value(10);
        assert!(k >= T::from_f64(32.0) && k * T::EPSILON <= T::from_f64(0.0625));
        let centre = match fields[1] {
            "z" => {
                counts[0] += 1;
                let z = ZShape::new(d, bf, tf, tw).unwrap();
                let expected = value(9);
                close(z.warping_constant(), expected, expected.abs(), k);
                z.shear_centre()
            }
            "angle" => {
                counts[1] += 1;
                assert_eq!(fields[9], "-");
                Angle::new(bf, d, tf).unwrap().shear_centre()
            }
            _ => panic!("unknown shape: {row}"),
        };
        for (actual, expected) in centre.into_iter().zip([value(7), value(8)]) {
            close(actual, expected, bf + d, k);
        }
    }
    assert_eq!(counts, [12, 3]);
}

#[test]
fn oracle_rows_f64() {
    replay::<f64>("f64");
}

#[test]
fn oracle_rows_f32() {
    replay::<f32>("f32");
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}
