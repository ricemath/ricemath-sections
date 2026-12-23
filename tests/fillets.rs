//! Given root fillets, when the radius is zero, then sharp results are unchanged.
use ricemath_sections::Shape;
use ricemath_sections::angle_z::Angle;
use ricemath_sections::channel_tee::{Channel, Tee};

#[test]
fn zero_radius_keeps_sharp_results() {
    assert_eq!(
        Channel::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        Channel::new(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
    assert_eq!(
        Tee::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        Tee::new(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
    assert_eq!(
        Angle::filleted(6.0_f64, 10.0, 0.5, 0.0).unwrap().section(),
        Angle::new(6.0, 10.0, 0.5).unwrap().section()
    );
}
