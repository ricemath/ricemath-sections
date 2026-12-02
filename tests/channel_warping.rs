//! Thin-wall shear centres and warping: independent oracle replay and scaling.
use ricemath_sections::Float;
use ricemath_sections::channel_tee::{Channel, Tee};

fn properties<T: Float>() {
    let v = T::from_f64;
    for (d, bf, tf, tw) in [(10.0, 4.0, 0.1, 0.1), (2.0, 0.2, 0.001, 0.002)] {
        let c = Channel::new(v(d), v(bf), v(tf), v(tw)).unwrap();
        let scaled = Channel::new(v(2.0 * d), v(2.0 * bf), v(2.0 * tf), v(2.0 * tw)).unwrap();
        let wide = Channel::new(v(d), v(2.0 * bf), v(tf), v(tw)).unwrap();
        assert!(c.shear_centre_x() < T::ZERO);
        assert!(c.warping_constant() > T::ZERO);
        assert!(wide.shear_centre_x() < c.shear_centre_x());
        let eps = T::EPSILON.to_f64();
        assert!(
            (scaled.shear_centre_x().to_f64() - 2.0 * c.shear_centre_x().to_f64()).abs()
                <= 32.0 * eps * bf
        );
        assert!(
            (scaled.warping_constant().to_f64() - 64.0 * c.warping_constant().to_f64()).abs()
                <= 32.0 * eps * 64.0 * c.warping_constant().to_f64()
        );
        let tee = Tee::new(v(d), v(bf), v(tf), v(tw)).unwrap();
        let tee2 = Tee::new(v(2.0 * d), v(2.0 * bf), v(2.0 * tf), v(2.0 * tw)).unwrap();
        assert!(
            (tee2.shear_centre_y().to_f64() - 2.0 * tee.shear_centre_y().to_f64()).abs()
                <= 32.0 * eps * d
        );
    }
}

#[test]
fn thin_wall_properties_for_both_types() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(kind: &str) {
    let mut count = 0;
    for line in include_str!("data/channel_warping.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split_whitespace().collect();
        assert_eq!(fields.len(), 10);
        if fields[0] != kind {
            continue;
        }
        let p: Vec<f64> = fields[2..].iter().map(|s| s.parse().unwrap()).collect();
        let [d, bf, tf, tw, x, cw, y, k] = p[..] else {
            panic!("invalid row")
        };
        assert!(k >= 32.0 && k.log2().fract().abs() < f64::EPSILON);
        let c = Channel::new(
            T::from_f64(d),
            T::from_f64(bf),
            T::from_f64(tf),
            T::from_f64(tw),
        )
        .unwrap();
        let t = Tee::new(
            T::from_f64(d),
            T::from_f64(bf),
            T::from_f64(tf),
            T::from_f64(tw),
        )
        .unwrap();
        for (actual, expected, scale) in [
            (c.shear_centre_x(), x, bf + x.abs()),
            (c.warping_constant(), cw, cw.abs()),
            (t.shear_centre_y(), y, d),
        ] {
            assert!(
                (actual.to_f64() - expected).abs() <= k * T::EPSILON.to_f64() * scale,
                "{} {}: {} vs {}",
                kind,
                fields[1],
                actual.to_f64(),
                expected
            );
        }
        count += 1;
    }
    assert_eq!(count, 15);
}

#[test]
fn oracle_f64_rows() {
    replay::<f64>("f64");
}

#[test]
fn oracle_f32_rows() {
    replay::<f32>("f32");
}
