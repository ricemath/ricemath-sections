//! Thin-wall shear centres and warping: independent oracle replay and scaling.
use ricemath_sections::Float;
use ricemath_sections::channel_tee::{Channel, Tee};

fn properties<T: Float>() {
    let v = T::from_f64;
    for (d, bf, tf, tw) in [(10.0, 4.0, 0.1, 0.1), (2.0, 0.2, 0.001, 0.002)] {
        let c = Channel::new(v(d), v(bf), v(tf), v(tw)).unwrap();
        let scaled = Channel::new(v(2.0*d), v(2.0*bf), v(2.0*tf), v(2.0*tw)).unwrap();
        let wide = Channel::new(v(d), v(2.0*bf), v(tf), v(tw)).unwrap();
        assert!(c.shear_centre_x() < T::ZERO);
        assert!(c.warping_constant() > T::ZERO);
        assert!(wide.shear_centre_x() < c.shear_centre_x());
        let eps = T::EPSILON.to_f64();
        assert!((scaled.shear_centre_x().to_f64() - 2.0*c.shear_centre_x().to_f64()).abs() <= 32.0*eps*bf);
        assert!((scaled.warping_constant().to_f64() - 64.0*c.warping_constant().to_f64()).abs() <= 32.0*eps*64.0*c.warping_constant().to_f64());
        let tee = Tee::new(v(d), v(bf), v(tf), v(tw)).unwrap();
        let tee2 = Tee::new(v(2.0*d), v(2.0*bf), v(2.0*tf), v(2.0*tw)).unwrap();
        assert!((tee2.shear_centre_y().to_f64() - 2.0*tee.shear_centre_y().to_f64()).abs() <= 32.0*eps*d);
    }
}

#[test]
fn thin_wall_properties_for_both_types() {
    properties::<f64>();
    properties::<f32>();
}
