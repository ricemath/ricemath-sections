//! Rounded tube oracle replay and geometry properties.
use ricemath_sections::hollow_box_ellipse::HollowRectangle;
use ricemath_sections::{Error, Shape};

#[test]
fn rounded_constructor() {
    // Given valid dimensions, when constructed, then both radii modes are accessible.
    let tube = HollowRectangle::rounded(8.0_f64, 6.0, 0.5, 1.0).unwrap();
    assert_eq!(tube.outer_radius(), 1.0);
    assert_eq!(HollowRectangle::new(8.0_f64, 6.0, 0.5).unwrap().outer_radius(), 0.0);
    assert!(tube.section().unwrap().area > 0.0);
}

macro_rules! errors {
    ($name:ident, $ty:ty) => {
        #[test]
        fn $name() {
            // Given invalid dimensions, when constructed, then the first input is named.
            for (b, h, t, r, expected) in [
                (0.0, 6.0, 0.5, 1.0, "width"),
                (8.0, <$ty>::NAN, 0.5, 1.0, "height"),
                (8.0, 6.0, 3.0, 1.0, "thickness"),
                (8.0, 6.0, 0.5, <$ty>::NAN, "outer_radius"),
                (8.0, 6.0, 0.5, <$ty>::INFINITY, "outer_radius"),
                (8.0, 6.0, 0.5, -1.0, "outer_radius"),
                (8.0, 6.0, 0.5, 0.0, "outer_radius"),
                (8.0, 6.0, 0.5, 0.5, "outer_radius"),
                (8.0, 6.0, 0.5, 0.25, "outer_radius"),
                (8.0, 6.0, 0.5, 3.0, "outer_radius"),
                (6.0, 8.0, 0.5, 3.0, "outer_radius"),
                (8.0, 6.0, 0.5, 4.0, "outer_radius"),
            ] {
                assert!(matches!(HollowRectangle::<$ty>::rounded(b, h, t, r),
                    Err(Error::InvalidInput { name, .. }) if name == expected));
            }
        }
    };
}
errors!(errors_f64, f64);
errors!(errors_f32, f32);
