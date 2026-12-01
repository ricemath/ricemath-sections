//! The Rust blocks of the documentation pages, one test per block.

use ricemath_sections::{Error, IShape, Rectangle, Shape, polygon};

#[test]
fn readme_moment_of_inertia_of_an_i_beam_section() -> Result<(), Error> {
    // Depth 10, flange width 6, flange thickness 1, web thickness 0.5 (one length unit).
    let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
    assert!((s.area - 16.0).abs() < 1e-12); // L^2
    assert!((s.ixx - 3184.0 / 12.0).abs() < 1e-9); // L^4
    assert!((s.zx_top - s.ixx / 5.0).abs() < 1e-9); // L^3
    assert!(s.zpx.is_some_and(|z| (z - 62.0).abs() < 1e-9)); // L^3
    Ok(())
}

#[test]
fn readme_handle_invalid_dimensions_and_other_errors() {
    let bad = Rectangle::new(-1.0_f64, 2.0);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput { name: "width", .. })
    ));
    let two = polygon(&[[0.0_f64, 0.0], [1.0, 0.0]]);
    assert!(matches!(two, Err(Error::TooFewVertices { count: 2 })));
    let line = polygon(&[[0.0_f64, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    assert!(matches!(line, Err(Error::ZeroArea)));
    let huge = Rectangle::new(1e30_f32, 1e30).and_then(|r| r.section());
    assert!(matches!(huge, Err(Error::OutOfRange { .. })));
}
