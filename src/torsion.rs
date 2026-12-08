//! St. Venant torsion constants in units of length to the fourth power.
//!
//! These scalars are independent of the coordinate frame. The rectangle uses an exact
//! series; the closed and open thin-wall formulas require thin walls. No warping constant
//! or shear area is computed. See the corresponding specs for validation and provenance.

use crate::input::{check_length, check_wall, positive};
use crate::{Error, Float};

/// Solid circle of diameter `d`: `J = pi d^4/32`, independent of frame.
///
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Use for a solid circular shaft; use [`torsion_hollow_circle`] for a tube.
/// `diameter` is a finite length greater than zero, not a radius.
/// The result is in the fourth power of the input length unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `diameter` is nonfinite or not greater than zero.
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_circle;
/// assert!(torsion_circle(2.0_f64)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`torsion_hollow_circle`] handles a circular tube;
/// [`torsion_ellipse`] handles unequal full axes.
pub fn torsion_circle<T: Float>(diameter: T) -> Result<T, Error> {
    check_length("diameter", diameter)?;
    let j = T::PI / T::from_f64(32.0) * (diameter * diameter) * (diameter * diameter);
    positive("j", j)
}

/// Hollow circle: `J = pi/8 t (d-t) (d^2+di^2)`, `di = d-2t`, independent of frame.
/// The factored form preserves precision for thin walls.
///
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Use for a circular tube, including thin walls; use [`torsion_circle`] for
/// a solid circle. `diameter` is the outer diameter, not the bore diameter.
/// `diameter` and `thickness` must be finite and positive, with
/// `2 * thickness < diameter`, in one length unit. The result has units of length^4;
/// a thickness equal to half the diameter is rejected.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `diameter` or `thickness` is nonfinite or not
/// greater than zero, or if `2 * thickness >= diameter` (named `thickness`).
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_hollow_circle;
/// assert!(torsion_hollow_circle(2.0_f64, 0.1)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`torsion_circle`] handles a solid circle;
/// [`torsion_thin_wall_closed`] handles other thin closed tubes.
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
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Use for a solid elliptical shaft; use [`torsion_circle`] when both axes
/// are equal. `width` and `height` are full axis lengths, not semiaxes;
/// both must be finite and greater than zero, in one length unit.
/// The result has units of length^4. Do not substitute the polar second moment
/// for the torsion constant of a noncircular section.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `width` or `height` is nonfinite or not greater than zero.
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_ellipse;
/// assert!(torsion_ellipse(4.0_f64, 2.0)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`torsion_circle`] is the equal-axis case;
/// [`crate::Ellipse::new`] gives ellipse area properties.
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
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Use for a solid equilateral triangle; [`crate::Triangle::new`] gives
/// area properties for a general triangle, but no general triangle torsion constant.
/// `side` is a finite length greater than zero; the result has units of length^4.
/// Do not pass the altitude in place of the side length.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `side` is nonfinite or not greater than zero.
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_equilateral_triangle;
/// assert!(torsion_equilateral_triangle(2.0_f64)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`crate::Triangle::new`] gives general triangle area properties;
/// [`torsion_rectangle`] gives the exact series for a solid rectangle.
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
/// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
///
/// # Usage
///
/// Use the exact series for a solid rectangle; use
/// [`torsion_thin_wall_open_approx`] for an assembly of thin strips.
/// `width` and `height` must be finite and greater than zero, in one length unit;
/// either may be the longer side, and squares are accepted. The result has units
/// of length^4. The polar second moment is not the rectangle's torsion constant.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `width` or `height` is nonfinite or not greater than zero.
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_rectangle;
/// assert!(torsion_rectangle(4.0_f64, 2.0)? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`torsion_thin_wall_open_approx`] approximates assemblies of thin strips;
/// [`crate::Rectangle::new`] gives rectangle area properties.
pub fn torsion_rectangle<T: Float>(width: T, height: T) -> Result<T, Error> {
    check_length("width", width)?;
    check_length("height", height)?;
    let (big, small) = if width >= height {
        (width, height)
    } else {
        (height, width)
    };
    let lambda5 = T::from_f64(1.004_523_762_795_139_6);
    let limit = T::from_f64(8.673_617_379_884_035e-19) * lambda5; // 2^-60 lambda5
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
/// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
///
/// # Usage
///
/// Use for a closed tube with thin walls; use [`torsion_thin_wall_open_approx`]
/// for an open section. `enclosed_area` must be finite and positive, in length^2,
/// bounded by the wall mid-line, not by the outer face. Supply a nonempty slice of
/// `[mid-line length, thickness]` pairs, each finite and positive in one length unit.
/// The result has units of length^4. Thinness and closure are caller assumptions;
/// they are not checked. For a circular tube use [`torsion_hollow_circle`] instead.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `enclosed_area` is nonfinite or not greater than
/// zero, or if `segments` is empty or contains a nonfinite or nonpositive entry
/// (named `segments`).
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_thin_wall_closed;
/// assert!(torsion_thin_wall_closed(4.0_f64, &[[8.0, 0.01]])? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`torsion_thin_wall_open_approx`] approximates open sections;
/// [`torsion_hollow_circle`] is exact for a circular tube.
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
/// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
///
/// # Usage
///
/// Use for an open section assembled from thin strips; use
/// [`torsion_thin_wall_closed`] for a closed tube. Supply a nonempty slice of
/// `[length, thickness]` pairs, each finite and positive in one length unit.
/// The result has units of length^4. Thinness is a caller assumption, not checked;
/// for a solid rectangular strip use [`torsion_rectangle`] for its exact series.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `segments` if the slice is empty or any length
/// or thickness is nonfinite or not greater than zero.
/// [`Error::OutOfRange`] named `j` if arithmetic produces a nonfinite result
/// or one below the smallest positive normal value of `T`, including zero.
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion_thin_wall_open_approx;
/// assert!(torsion_thin_wall_open_approx(&[[2.0_f64, 0.01]])? > 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`torsion_thin_wall_closed`] handles closed tubes;
/// [`torsion_rectangle`] uses the exact series for a solid rectangle.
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
