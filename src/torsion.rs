//! St. Venant torsion constants in units of length to the fourth power.
//!
//! These scalars are independent of the coordinate frame. The rectangle uses an exact
//! series; the closed and open thin-wall formulas require thin walls. No warping constant
//! or shear area is computed. See the corresponding specs for validation and provenance.

#![expect(
    clippy::unreadable_literal,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::input::{check_length, check_wall, positive};
use crate::{Error, Float};

/// Solid circle of diameter `d`: `J = pi d^4/32`, independent of frame.
///
/// # Errors
/// Invalid `diameter` gives `InvalidInput`; a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_circle;
/// assert!(torsion_circle(2.0_f64)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_circle<T: Float>(diameter: T) -> Result<T, Error> {
    check_length("diameter", diameter)?;
    let j = T::PI / T::from_f64(32.0) * (diameter * diameter) * (diameter * diameter);
    positive("j", j)
}

/// Hollow circle: `J = pi/8 t (d-t) (d^2+di^2)`, `di = d-2t`, independent of frame.
/// The factored form preserves precision for thin walls.
///
/// # Errors
/// Invalid `diameter` or `thickness` (including `2t >= d`) gives `InvalidInput`;
/// a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_hollow_circle;
/// assert!(torsion_hollow_circle(2.0_f64, 0.1)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_hollow_circle<T: Float>(diameter: T, thickness: T) -> Result<T, Error> {
    check_length("diameter", diameter)?;
    check_length("thickness", thickness)?;
    check_wall("thickness", thickness, diameter)?;
    let di = diameter - T::TWO * thickness;
    let j = T::PI / T::from_f64(8.0)
        * thickness
        * (diameter - thickness)
        * (diameter * diameter + di * di);
    positive("j", j)
}

/// Solid ellipse with full axes `width`, `height`, independent of frame.
/// For semiaxes `a`, `b` and `t = a b`, `J = pi t (t^2/(a^2+b^2))`.
///
/// # Errors
/// Invalid axes give `InvalidInput`; a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_ellipse;
/// assert!(torsion_ellipse(4.0_f64, 2.0)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_ellipse<T: Float>(width: T, height: T) -> Result<T, Error> {
    check_length("width", width)?;
    check_length("height", height)?;
    let (a, b) = (width / T::TWO, height / T::TWO);
    let t = a * b;
    let j = T::PI * t * (t * t / (a * a + b * b));
    positive("j", j)
}

/// Equilateral triangle: `J = sqrt(3) side^4/80`, independent of frame.
///
/// # Errors
/// Invalid `side` gives `InvalidInput`; a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_equilateral_triangle;
/// assert!(torsion_equilateral_triangle(2.0_f64)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_equilateral_triangle<T: Float>(side: T) -> Result<T, Error> {
    check_length("side", side)?;
    let j = T::from_f64(3.0).sqrt() * (side * side) * (side * side) / T::from_f64(80.0);
    positive("j", j)
}

/// Solid rectangle, independent of frame, with long side `L` and short side `S`.
/// `J = L S^3 [1/3 - (64/pi^5)(S/L)(lambda5-tail)]`, where
/// `lambda5 = 31 zeta(5)/32` and `tail = sum 2/((exp(n pi L/S)+1)n^5)` for odd `n`.
/// Terms stop at `2^-60 lambda5` (at most through `n = 4001`).
///
/// # Errors
/// Invalid dimensions give `InvalidInput`; a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_rectangle;
/// assert!(torsion_rectangle(4.0_f64, 2.0)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_rectangle<T: Float>(width: T, height: T) -> Result<T, Error> {
    check_length("width", width)?;
    check_length("height", height)?;
    let (big, small) = if width >= height {
        (width, height)
    } else {
        (height, width)
    };
    let lambda5 = T::from_f64(1.0045237627951396);
    let limit = T::from_f64(8.673617379884035e-19) * lambda5; // 2^-60 lambda5
    let mut tail = T::ZERO;
    for n in (1..=4001_u32).step_by(2) {
        let nf = T::from_u32(n);
        let x = nf * T::PI * big / (T::TWO * small);
        let n64 = f64::from(n);
        let n5 = T::from_f64((n64 * n64) * (n64 * n64) * n64);
        let term = T::TWO / ((T::TWO * x).exp() + T::ONE) / n5;
        tail += term;
        if term <= limit {
            break;
        }
    }
    let pi2 = T::PI * T::PI;
    let bracket = T::ONE / T::from_f64(3.0)
        - T::from_f64(64.0) / (pi2 * pi2 * T::PI) * (small / big) * (lambda5 - tail);
    let j = big * small * small * small * bracket;
    positive("j", j)
}

/// Bredt thin-wall formula for a closed tube: `J = 4 A^2 / sum(length/thickness)`.
/// `enclosed_area` is bounded by the wall mid-line; segments are `[length, thickness]`.
/// The result is independent of frame. This is a thin-wall formula.
///
/// # Errors
/// Invalid area or empty/invalid segments give `InvalidInput`;
/// a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_thin_wall_closed;
/// assert!(torsion_thin_wall_closed(4.0_f64, &[[8.0, 0.01]])? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_thin_wall_closed<T: Float>(
    enclosed_area: T,
    segments: &[[T; 2]],
) -> Result<T, Error> {
    check_length("enclosed_area", enclosed_area)?;
    check_segments(segments)?;
    let mut sum = T::ZERO;
    for &[length, thickness] in segments {
        sum += length / thickness;
    }
    let j = T::from_f64(4.0) * enclosed_area * enclosed_area / sum;
    positive("j", j)
}

/// Thin-wall approximation for an open section: `J = sum(length thickness^3)/3`.
/// Segments are `[length, thickness]`; the result is independent of frame.
///
/// # Errors
/// Empty/invalid segments give `InvalidInput` with name `segments`;
/// a nonfinite or subnormal `j` gives `OutOfRange`.
///
/// ```
/// use ricemath_sections::torsion::torsion_thin_wall_open_approx;
/// assert!(torsion_thin_wall_open_approx(&[[2.0_f64, 0.01]])? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub fn torsion_thin_wall_open_approx<T: Float>(segments: &[[T; 2]]) -> Result<T, Error> {
    check_segments(segments)?;
    let mut sum = T::ZERO;
    for &[length, thickness] in segments {
        sum += length * thickness * thickness * thickness;
    }
    let j = sum / T::from_f64(3.0);
    positive("j", j)
}

fn check_segments<T: Float>(segments: &[[T; 2]]) -> Result<(), Error> {
    if segments.is_empty() {
        return Err(Error::InvalidInput {
            name: "segments",
            reason: "must not be empty",
        });
    }
    for &[length, thickness] in segments {
        check_length("segments", length)?;
        check_length("segments", thickness)?;
    }
    Ok(())
}
