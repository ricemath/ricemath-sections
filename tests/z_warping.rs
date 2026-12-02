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
        let twice = ZShape::new(d * T::TWO, bf * T::TWO, tf * T::TWO, tw * T::TWO)
            .unwrap();
        close(twice.warping_constant(), cw * T::from_f64(64.0), cw * T::from_f64(64.0), k);
        let angle = Angle::new(bf, d, tf).unwrap();
        let [x, y] = angle.shear_centre();
        close(x, tf * T::HALF, bf + d, k);
        close(y, tf * T::HALF, bf + d, k);
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}
