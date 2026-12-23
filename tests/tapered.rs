//! Given tapered flanges, when the slope is zero, then sharp results are unchanged.
use ricemath_sections::Shape;
use ricemath_sections::channel_tee::Channel;
use ricemath_sections::i_shape::IShape;

#[test]
fn zero_slope_keeps_sharp_results() {
    assert_eq!(
        Channel::tapered(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        Channel::new(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
    assert_eq!(
        IShape::symmetric_tapered(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        IShape::symmetric(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
}
