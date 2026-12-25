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
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_circle`.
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
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_hollow_circle`.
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
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_ellipse`.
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
///
/// # References
///
/// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_equilateral_triangle`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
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
///
/// # References
///
/// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_rectangle`. Open gap: series of the Prandtl stress function; no source text was read and the series is not derived here.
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
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_thin_wall_closed`.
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
///
/// # References
///
/// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/torsion.md#torsion_thin_wall_open_approx`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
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

// ---- Uncertain forms (`_u` and `_propagate`) ----------------------------------------------
// The value is the plain result (same bits). The derivatives are the exact formulas of each
// function, calculated in f64; the correlation matrix is optional (identity when none).

use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, near, near_zero, prep, single, std_of,
};

const PI64: f64 = core::f64::consts::PI;

/// The function type of a one-input `_propagate` form.
type Prop1<T> =
    fn([T; 1], [T; 1], Option<&[[T; 1]; 1]>) -> Result<Propagated<T, 1>, UncertainError>;

fn one_u<T: Float>(m: Measured<T>, f: Prop1<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(f([m.value()], [m.std_dev()], None)?.output)
}

/// `torsion_circle` with an uncertain diameter: the standard deviation of J.
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_circle_u;
/// use ricemath_sections::uncertain::Measured;
/// let j = torsion_circle_u(Measured::new(10.0_f64, 0.1)?)?;
/// assert!(j.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_circle_propagate`] is the other form; [`torsion_circle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_circle`.
pub fn torsion_circle_u<T: Float>(diameter: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    one_u(diameter, torsion_circle_propagate)
}

/// `torsion_circle` with arrays of value and `std_dev` (`[diameter]`), an optional correlation
/// matrix, and the gradient.
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// As [`torsion_circle_u`]; [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_circle_propagate;
/// let p = torsion_circle_propagate([10.0_f64], [0.1], None)?;
/// assert!((p.gradient[0] - core::f64::consts::PI / 8.0 * 1000.0).abs() < 1e-9);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_circle_u`] is the other form; [`torsion_circle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_circle`.
pub fn torsion_circle_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["diameter"])?;
    let value = torsion_circle(values[0])?;
    let d = p.v[0];
    let g = [PI64 / 8.0 * d * d * d];
    let w = if near_zero(d, p.sd[0]) {
        Some(near("diameter"))
    } else {
        None
    };
    single(value, g, std_of(&g, &p), w)
}

/// `torsion_hollow_circle` with uncertain inputs (diameter, thickness).
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_hollow_circle_u;
/// use ricemath_sections::uncertain::Measured;
/// let j = torsion_hollow_circle_u(Measured::new(10.0_f64, 0.1)?, Measured::new(1.0, 0.05)?)?;
/// assert!(j.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_hollow_circle_propagate`] is the other form; [`torsion_hollow_circle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_hollow_circle`.
pub fn torsion_hollow_circle_u<T: Float>(
    diameter: Measured<T>,
    thickness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [diameter.value(), thickness.value()];
    let s = [diameter.std_dev(), thickness.std_dev()];
    Ok(torsion_hollow_circle_propagate(v, s, None)?.output)
}

/// `torsion_hollow_circle` with arrays (`[diameter, thickness]`), an optional correlation
/// matrix, and the gradient. The warning `near_limit` names `thickness` when the wall is
/// within 2 standard deviations of half the diameter (or of 0).
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// As [`torsion_hollow_circle_u`]; [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_hollow_circle_propagate;
/// let p = torsion_hollow_circle_propagate([10.0_f64, 1.0], [0.0, 0.0], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_hollow_circle_u`] is the other form; [`torsion_hollow_circle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_hollow_circle`.
pub fn torsion_hollow_circle_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["diameter", "thickness"])?;
    let value = torsion_hollow_circle(values[0], values[1])?;
    let (d, t) = (p.v[0], p.v[1]);
    let di = d - 2.0 * t;
    let sum = d * d + di * di;
    let g = [
        PI64 / 8.0 * t * (sum + (d - t) * (2.0 * d + 2.0 * di)),
        PI64 / 8.0 * (di * sum - 4.0 * t * (d - t) * di),
    ];
    // The wall relation: di = d - 2 t must stay above 0.
    let rho = p.r.map_or(0.0, |m| m[0][1]);
    let var_di = p.sd[0] * p.sd[0] + 4.0 * p.sd[1] * p.sd[1] - 4.0 * rho * p.sd[0] * p.sd[1];
    let sd_di = libm::sqrt(if var_di > 0.0 { var_di } else { 0.0 });
    let w = if near_zero(d, p.sd[0]) {
        Some(near("diameter"))
    } else if near_zero(t, p.sd[1]) || near_zero(di, sd_di) {
        Some(near("thickness"))
    } else {
        None
    };
    single(value, g, std_of(&g, &p), w)
}

/// `torsion_ellipse` with uncertain inputs (width, height).
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_ellipse_u;
/// use ricemath_sections::uncertain::Measured;
/// let j = torsion_ellipse_u(Measured::new(6.0_f64, 0.1)?, Measured::new(4.0, 0.1)?)?;
/// assert!(j.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_ellipse_propagate`] is the other form; [`torsion_ellipse`] is the plain call.
///
/// # References
///
/// Same method as `torsion_ellipse`.
pub fn torsion_ellipse_u<T: Float>(
    width: Measured<T>,
    height: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [width.value(), height.value()];
    let s = [width.std_dev(), height.std_dev()];
    Ok(torsion_ellipse_propagate(v, s, None)?.output)
}

/// `torsion_ellipse` with arrays (`[width, height]`), an optional correlation matrix, and the
/// gradient.
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// As [`torsion_ellipse_u`]; [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_ellipse_propagate;
/// let p = torsion_ellipse_propagate([6.0_f64, 4.0], [0.1, 0.1], None)?;
/// assert!(p.gradient[0] > 0.0 && p.gradient[1] > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_ellipse_u`] is the other form; [`torsion_ellipse`] is the plain call.
///
/// # References
///
/// Same method as `torsion_ellipse`.
pub fn torsion_ellipse_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["width", "height"])?;
    let value = torsion_ellipse(values[0], values[1])?;
    let (a, b) = (p.v[0] / 2.0, p.v[1] / 2.0);
    let q = a * a + b * b;
    let da = PI64 * a * a * b * b * b * (a * a + 3.0 * b * b) / (q * q);
    let db = PI64 * a * a * a * b * b * (3.0 * a * a + b * b) / (q * q);
    let g = [da / 2.0, db / 2.0];
    let w = if near_zero(p.v[0], p.sd[0]) {
        Some(near("width"))
    } else if near_zero(p.v[1], p.sd[1]) {
        Some(near("height"))
    } else {
        None
    };
    single(value, g, std_of(&g, &p), w)
}

/// `torsion_equilateral_triangle` with an uncertain side.
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_equilateral_triangle_u;
/// use ricemath_sections::uncertain::Measured;
/// let j = torsion_equilateral_triangle_u(Measured::new(4.0_f64, 0.05)?)?;
/// assert!(j.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_equilateral_triangle_propagate`] is the other form; [`torsion_equilateral_triangle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_equilateral_triangle`.
pub fn torsion_equilateral_triangle_u<T: Float>(
    side: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    one_u(side, torsion_equilateral_triangle_propagate)
}

/// `torsion_equilateral_triangle` with arrays (`[side]`), an optional correlation matrix, and
/// the gradient.
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// As [`torsion_equilateral_triangle_u`]; [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_equilateral_triangle_propagate;
/// let p = torsion_equilateral_triangle_propagate([2.0_f64], [0.0], None)?;
/// assert!(p.gradient[0] > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_equilateral_triangle_u`] is the other form; [`torsion_equilateral_triangle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_equilateral_triangle`.
pub fn torsion_equilateral_triangle_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["side"])?;
    let value = torsion_equilateral_triangle(values[0])?;
    let s = p.v[0];
    let g = [libm::sqrt(3.0) / 20.0 * s * s * s];
    let w = if near_zero(s, p.sd[0]) {
        Some(near("side"))
    } else {
        None
    };
    single(value, g, std_of(&g, &p), w)
}

/// J of a rectangle by the formula with `big` as the long side, written for any `big`, `small`
/// (the plain call uses it with big >= small). Returns the value and the two derivatives.
fn rectangle_formula(big: f64, small: f64) -> (f64, f64, f64) {
    const LAMBDA5: f64 = 1.004_523_762_795_139_6;
    let rho = big / small;
    let (mut tail, mut dtail) = (0.0, 0.0);
    let mut n = 1.0_f64;
    while n < 4002.0 {
        let x = n * PI64 * rho;
        if x > 700.0 {
            break;
        }
        let e = libm::exp(x);
        let n5 = n * n * n * n * n;
        let term = 2.0 / (e + 1.0) / n5;
        tail += term;
        dtail -= 2.0 * n * PI64 * e / ((e + 1.0) * (e + 1.0)) / n5;
        if term <= 8.673_617_379_884_035e-19 * LAMBDA5 {
            break;
        }
        n += 2.0;
    }
    let pi5 = PI64 * PI64 * PI64 * PI64 * PI64;
    let k = 64.0 / pi5;
    let s2 = small * small;
    let s3 = s2 * small;
    let j = big * s3 / 3.0 - k * s3 * small * (LAMBDA5 - tail);
    let dbig = s3 / 3.0 + k * s3 * dtail;
    let dsmall = big * s2 - 4.0 * k * s3 * (LAMBDA5 - tail) - k * s2 * big * dtail;
    (j, dbig, dsmall)
}

/// `torsion_rectangle` with uncertain inputs (width, height). The plain function swaps the two
/// at width = height: a corner (the step is 0), shown by the warning `near_limit` on `width`.
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_rectangle_u;
/// use ricemath_sections::uncertain::Measured;
/// let j = torsion_rectangle_u(Measured::new(6.0_f64, 0.1)?, Measured::new(4.0, 0.1)?)?;
/// assert!(j.std_dev > 0.0 && j.warning.is_none());
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_rectangle_propagate`] is the other form; [`torsion_rectangle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_rectangle`.
pub fn torsion_rectangle_u<T: Float>(
    width: Measured<T>,
    height: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [width.value(), height.value()];
    let s = [width.std_dev(), height.std_dev()];
    Ok(torsion_rectangle_propagate(v, s, None)?.output)
}

/// `torsion_rectangle` with arrays (`[width, height]`), an optional correlation matrix, and the
/// gradient. Within 2 standard deviations of width = height the result is a corner: the `std_dev`
/// is `u + s` (u: the larger `std_dev` of the two sides, s: the step of J at the seam), the
/// gradient is that of the side that gives u, scaled by `(u + s) / u`.
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// As [`torsion_rectangle_u`]; [`UncertainError::BadCorrelation`]; [`UncertainError::Unavailable`]
/// when the step at the seam is larger than 0.01 u (a jump).
///
/// # Examples
///
/// ```
/// use ricemath_sections::torsion::torsion_rectangle_propagate;
/// let p = torsion_rectangle_propagate([5.0_f64, 5.0], [0.1, 0.1], None)?;
/// assert!(p.output.warning.is_some());
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`torsion_rectangle_u`] is the other form; [`torsion_rectangle`] is the plain call.
///
/// # References
///
/// Same method as `torsion_rectangle`.
pub fn torsion_rectangle_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["width", "height"])?;
    let value = torsion_rectangle(values[0], values[1])?;
    let (w, h) = (p.v[0], p.v[1]);
    // Side A: width is the long side. Side B: height is the long side.
    let (_, a_big, a_small) = rectangle_formula(w, h);
    let (_, b_big, b_small) = rectangle_formula(h, w);
    let ga = [a_big, a_small];
    let gb = [b_small, b_big];
    let plain_side = if w >= h { ga } else { gb };
    let rho = p.r.map_or(0.0, |m| m[0][1]);
    let var_diff = p.sd[0] * p.sd[0] + p.sd[1] * p.sd[1] - 2.0 * rho * p.sd[0] * p.sd[1];
    let sd_diff = libm::sqrt(if var_diff > 0.0 { var_diff } else { 0.0 });
    let mut warning = if near_zero(w, p.sd[0]) {
        Some(near("width"))
    } else if near_zero(h, p.sd[1]) {
        Some(near("height"))
    } else {
        None
    };
    let (mut g, mut sd) = (plain_side, std_of(&plain_side, &p));
    if sd_diff > 0.0 && (w - h).abs() <= 2.0 * sd_diff {
        let (ua, ub) = (std_of(&ga, &p), std_of(&gb, &p));
        let (gu, u) = if ua >= ub { (ga, ua) } else { (gb, ub) };
        // The step of J across the seam: both sides at the seam point (the mean of w and h).
        let m = f64::midpoint(w, h);
        let step = (rectangle_formula(m, m).0 - rectangle_formula(m, m).0).abs();
        if step > 0.01 * u {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "J has a jump at width = height",
            }));
        }
        let total = u + step;
        let scale = if u > 0.0 { total / u } else { 1.0 };
        g = [gu[0] * scale, gu[1] * scale];
        sd = total;
        if warning.is_none() {
            warning = Some(near("width"));
        }
    }
    single(value, g, sd, warning)
}
