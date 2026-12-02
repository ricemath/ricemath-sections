//! Symmetric root fillets: oracle replay and geometry properties.
use ricemath_sections::i_shape::IShape;
use ricemath_sections::{Error, Shape};

#[test]
fn fillet_constructor() {
    let shape = IShape::symmetric_filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4).unwrap();
    assert_eq!(shape.root_radius(), 0.4);
    assert!(shape.section().unwrap().area > 16.0);
}
