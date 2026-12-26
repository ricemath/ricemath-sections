//! The `_u` functions take the shared `num_core::measured::Measured` with no conversion.

use num_core::measured::Measured;
use ricemath_sections::torsion::{torsion_circle, torsion_circle_u};
use ricemath_sections::uncertain::UncertainError;

#[test]
fn shared_value_goes_into_u_function() -> Result<(), Box<dyn core::error::Error>> {
    let d: Measured<f64> = Measured::new(10.0, 0.1)?;
    let u = torsion_circle_u(d)?;
    assert_eq!(u.value.to_bits(), torsion_circle(10.0_f64)?.to_bits());
    assert!(u.std_dev > 0.0);
    Ok(())
}

#[test]
fn from_fraction_has_no_uncertainty() -> Result<(), Box<dyn core::error::Error>> {
    let f = num_core::Fraction::new(5, 2).ok_or("fraction")?;
    let m = Measured::<f64>::from_fraction(f).ok_or("float")?;
    assert_eq!((m.value(), m.std_dev()), (2.5, 0.0));
    let _ = ricemath_sections::uncertain::Fraction::new(1, 2);
    Ok(())
}

fn lib_err() -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, -1.0)?)
}

#[test]
fn bad_std_dev_text_is_unchanged() {
    let e = lib_err().err();
    assert_eq!(
        e.map(|e| e.to_string()).as_deref(),
        Some("std_dev is negative, infinite or NaN")
    );
}
