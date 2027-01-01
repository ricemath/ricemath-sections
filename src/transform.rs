//! The transform rules of second moments: the parallel-axis shift, the rotation of the axes,
//! and the principal moments. Every shape row and the composite row use them.
//!
//! Design point S6 (`PLAN.md`). Written in the seed of the crate. Source: textbook mechanics
//! of materials (the parallel-axis theorem and the transformation of the second-moment
//! tensor, as in Mohr's circle); no text was read for the seed (`read: none`).

use crate::float::Float;

/// Three second moments of area about one pair of perpendicular axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moments<T> {
    /// The integral of `y^2` (about the x axis).
    pub ixx: T,
    /// The integral of `x^2` (about the y axis).
    pub iyy: T,
    /// The product of inertia, the integral of `x y`.
    pub ixy: T,
}

/// The principal second moments and the angle of the first principal axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Principal<T> {
    /// The larger principal moment.
    pub i1: T,
    /// The smaller principal moment (`i2 <= i1`).
    pub i2: T,
    /// The angle from the x axis to the axis of `i1`, counterclockwise, in `(-pi/2, pi/2]`.
    pub theta: T,
}

/// Moves centroidal moments to parallel axes through a point from which the centroid is at
/// `(dx, dy)`: `ixx + area dy^2`, `iyy + area dx^2`, `ixy + area dx dy` (the parallel-axis
/// rule).
/// Nonfinite inputs propagate through unchecked arithmetic as NaN or infinite fields without panicking.
///
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Move centroidal moments to parallel axes; use [`rotate`] to turn axes instead.
/// Give `m` in length^4, positive `area` in length^2, and signed `dx`, `dy` in the
/// same length unit. The offsets locate the centroid relative to the new axes.
/// Inputs should be finite; no ranges are checked. The result is in length^4.
/// Do not apply this addition to moments already shifted from the centroid.
///
/// Rounding occurs at the magnitude of the shifted moments. If a parallel-axis
/// term is much larger than its centroidal moment, the addition can lose bits
/// of that moment. Subtracting the term with a negative `area` cannot recover
/// those bits; assess round-trip error against the shifted moment's magnitude.
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Moments, shift};
/// // A 2 x 1 rectangle (ixx = 1/6) moved so that its centroid is 3 above the new axis.
/// let m = shift(Moments { ixx: 2.0 / 12.0, iyy: 8.0 / 12.0, ixy: 0.0 }, 2.0, 0.0, 3.0_f64);
/// assert!((m.ixx - (1.0 / 6.0 + 18.0)).abs() < 1e-14);
///
/// // A large parallel-axis term can round away a small centroidal moment.
/// let small = Moments { ixx: 1.0, iyy: 1.0, ixy: 0.0 };
/// let moved = shift(small, 1.0, 0.0, 134_217_728.0_f64);
/// let back = shift(moved, -1.0, 0.0, 134_217_728.0_f64);
/// assert_eq!(back.ixx, 0.0);
/// ```
///
/// # See also
///
/// [`rotate`] turns axes without translating them;
/// [`principal`] finds the principal moments and their axis angle.
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/transform.md#shift`.
pub fn shift<T: Float>(m: Moments<T>, area: T, dx: T, dy: T) -> Moments<T> {
    Moments {
        ixx: m.ixx + area * dy * dy,
        iyy: m.iyy + area * dx * dx,
        ixy: m.ixy + area * dx * dy,
    }
}

/// The moments of the same area about axes `u, v` that are turned by `angle` (radians,
/// counterclockwise) from `x, y`:
///
/// ```text
/// iuu = (ixx + iyy)/2 + (ixx - iyy)/2 cos 2a - ixy sin 2a
/// ivv = (ixx + iyy)/2 - (ixx - iyy)/2 cos 2a + ixy sin 2a
/// iuv = (ixx - iyy)/2 sin 2a + ixy cos 2a
/// ```
///
/// To get the moments of an area that is turned by `a` in a fixed frame, use `-a`.
///
/// Nonfinite inputs propagate through unchecked arithmetic as NaN or infinite fields without panicking.
///
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Find moments about turned axes; use [`shift`] for a change of axis origin.
/// Give finite `m` in length^4 and a finite `angle` in radians, counterclockwise;
/// no angle range is imposed or checked. The result is in length^4.
/// Do not pass degrees. To turn the area in fixed axes, pass the negative angle;
/// use [`principal`] to find the angle that removes the product of inertia.
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Moments, rotate};
/// let m = rotate(Moments { ixx: 3.0, iyy: 1.0, ixy: 0.0 }, core::f64::consts::FRAC_PI_2);
/// assert!((m.ixx - 1.0).abs() < 1e-15 && (m.iyy - 3.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`shift`] translates parallel axes;
/// [`principal`] finds the angle of the larger principal moment.
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/transform.md#rotate`.
pub fn rotate<T: Float>(m: Moments<T>, angle: T) -> Moments<T> {
    // A zero rotation returns the input unchanged, so it adds no rounding error.
    if angle == T::ZERO {
        return m;
    }
    let a2 = angle + angle;
    let (s, c) = (a2.sin(), a2.cos());
    let mean = (m.ixx + m.iyy) * T::HALF;
    let half = (m.ixx - m.iyy) * T::HALF;
    Moments {
        ixx: mean + half * c - m.ixy * s,
        iyy: mean - half * c + m.ixy * s,
        ixy: half * s + m.ixy * c,
    }
}

/// The principal moments and the angle of the first principal axis.
///
/// When `ixy = 0`, `i1` and `i2` are `ixx` and `iyy` (larger first) exactly, and the angle
/// is 0 (`ixx >= iyy`) or `pi/2`. Else `r = hypot((ixx - iyy)/2, ixy)`,
/// `i1 = (ixx + iyy)/2 + r`, `i2 = (ixx + iyy)/2 - r`, `theta = atan2(-2 ixy, ixx - iyy) / 2`.
/// The rounded angle `-pi/2` is given as `pi/2` (the same axis), so the angle is in
/// `(-pi/2, pi/2]`. When `i1` and `i2` are nearly equal, the angle is ill-conditioned (design
/// point S7).
///
/// Nonfinite inputs can produce NaN or infinite moments and a finite or NaN angle without panicking.
///
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
///
/// Find extreme second moments and their axis direction; use [`rotate`] when
/// the axis angle is already known. Give finite `m` in length^4; no validity checks
/// are made. Returned moments have the same units, with `i1 >= i2`, and `theta`
/// is in radians in `(-pi/2, pi/2]`. Do not treat it as degrees.
/// When the moments are nearly equal, small perturbations can change the angle
/// substantially; the angle is not a reliable orientation in that case.
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Moments, principal};
/// let p = principal(Moments { ixx: 2.0, iyy: 2.0, ixy: -1.0_f64 });
/// assert_eq!((p.i1, p.i2), (3.0, 1.0));
/// assert!((p.theta - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`rotate`] evaluates moments at a chosen angle, including `theta`;
/// [`shift`] moves centroidal moments to parallel axes.
///
/// # References
///
/// derived; `gere_goodno` (Gere and Goodno, unknown), see-also, locator missing, not read (no source text was read). Method: `docs/methods/transform.md#principal`.
pub fn principal<T: Float>(m: Moments<T>) -> Principal<T> {
    if m.ixy == T::ZERO {
        return if m.ixx >= m.iyy {
            Principal {
                i1: m.ixx,
                i2: m.iyy,
                theta: T::ZERO,
            }
        } else {
            Principal {
                i1: m.iyy,
                i2: m.ixx,
                theta: T::PI * T::HALF,
            }
        };
    }
    let mean = (m.ixx + m.iyy) * T::HALF;
    let r = ((m.ixx - m.iyy) * T::HALF).hypot(m.ixy);
    let half_pi = T::PI * T::HALF;
    let mut theta = (-(m.ixy + m.ixy)).atan2(m.ixx - m.iyy) * T::HALF;
    if theta <= -half_pi {
        // The rounded angle is the excluded end of the range: give the other end (same axis).
        theta = half_pi;
    }
    Principal {
        i1: mean + r,
        i2: mean - r,
        theta,
    }
}

// ---- Uncertain forms (`_u` and `_propagate`) ----------------------------------------------

use crate::uncertain::{
    Field, Measured, Unavailable, UncertainError, finish, prep, std_of, variance,
};

/// The outputs of an uncertain `shift` or `rotate`: each is available or has a reason.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct UncertainMoments<T> {
    /// The second moment about x.
    pub ixx: Field<T>,
    /// The second moment about y.
    pub iyy: Field<T>,
    /// The product moment.
    pub ixy: Field<T>,
}

/// The result of `shift_propagate` and `rotate_propagate`: the outputs and, for each output
/// (`ixx`, `iyy`, `ixy`), the full gradient over the inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct MomentsPropagated<T, const N: usize> {
    /// The outputs.
    pub output: UncertainMoments<T>,
    /// `gradient[k][i]`: derivative of output k with respect to input i.
    pub gradient: [[T; N]; 3],
}

/// Builds the three outputs from the plain result and the gradients.
fn moments_out<T: Float, const N: usize>(
    plain: Moments<T>,
    grads: [[f64; N]; 3],
    p: &crate::uncertain::Prep<N>,
) -> MomentsPropagated<T, N> {
    let out = |v: T, g: &[f64; N]| finish(v, std_of(g, p), None);
    MomentsPropagated {
        output: UncertainMoments {
            ixx: out(plain.ixx, &grads[0]),
            iyy: out(plain.iyy, &grads[1]),
            ixy: out(plain.ixy, &grads[2]),
        },
        gradient: grads.map(|g| g.map(T::from_f64)),
    }
}

/// `shift` with uncertain inputs, in the order `ixx, iyy, ixy, area, dx, dy`.
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError`] never comes from the plain call (it has no check); it gives
/// [`UncertainError::BadStdDev`] only.
///
/// # Examples
///
/// ```
/// use ricemath_sections::transform::shift_u;
/// use ricemath_sections::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s);
/// let r = shift_u(m(5.0_f64, 0.1)?, m(2.0, 0.1)?, m(0.5, 0.0)?, m(3.0, 0.1)?, m(1.0, 0.01)?, m(2.0, 0.01)?)?;
/// assert!(r.ixx?.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`shift_propagate`] is the other form; [`shift`] is the plain call.
///
/// # References
///
/// Same method as `shift`.
pub fn shift_u<T: Float>(
    ixx: Measured<T>,
    iyy: Measured<T>,
    ixy: Measured<T>,
    area: Measured<T>,
    dx: Measured<T>,
    dy: Measured<T>,
) -> Result<UncertainMoments<T>, UncertainError> {
    let ms = [ixx, iyy, ixy, area, dx, dy];
    Ok(shift_propagate(ms.map(|m| m.value()), ms.map(|m| m.std_dev()), None)?.output)
}

/// `shift` with arrays (`[ixx, iyy, ixy, area, dx, dy]`), an optional correlation matrix, and
/// the gradient of each output.
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::transform::shift_propagate;
/// let p = shift_propagate([5.0_f64, 2.0, 0.5, 3.0, 1.0, 2.0], [0.0; 6], None)?;
/// assert_eq!(p.gradient[0][3], 4.0); // d ixx / d area = dy^2
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`shift_u`] is the other form; [`shift`] is the plain call.
///
/// # References
///
/// Same method as `shift`.
pub fn shift_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
) -> Result<MomentsPropagated<T, 6>, UncertainError> {
    let p = prep(
        &values,
        &std_dev,
        corr,
        ["ixx", "iyy", "ixy", "area", "dx", "dy"],
    )?;
    let plain = shift(
        Moments {
            ixx: values[0],
            iyy: values[1],
            ixy: values[2],
        },
        values[3],
        values[4],
        values[5],
    );
    let (a, dx, dy) = (p.v[3], p.v[4], p.v[5]);
    let grads = [
        [1.0, 0.0, 0.0, dy * dy, 0.0, 2.0 * a * dy],
        [0.0, 1.0, 0.0, dx * dx, 2.0 * a * dx, 0.0],
        [0.0, 0.0, 1.0, dx * dy, a * dy, a * dx],
    ];
    Ok(moments_out(plain, grads, &p))
}

/// `rotate` with uncertain inputs, in the order `ixx, iyy, ixy, angle` (radians).
///
/// # Usage
///
/// Use when the inputs are measured and the result needs a standard deviation. Each input is one [`Measured`] in the order of the plain call; the value has the same bits as the plain result.
///
/// # Errors
/// [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::transform::rotate_u;
/// use ricemath_sections::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s);
/// let r = rotate_u(m(5.0_f64, 0.1)?, m(2.0, 0.1)?, m(0.5, 0.0)?, m(0.3, 0.01)?)?;
/// assert!(r.ixy?.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`rotate_propagate`] is the other form; [`rotate`] is the plain call.
///
/// # References
///
/// Same method as `rotate`.
pub fn rotate_u<T: Float>(
    ixx: Measured<T>,
    iyy: Measured<T>,
    ixy: Measured<T>,
    angle: Measured<T>,
) -> Result<UncertainMoments<T>, UncertainError> {
    let ms = [ixx, iyy, ixy, angle];
    Ok(rotate_propagate(ms.map(|m| m.value()), ms.map(|m| m.std_dev()), None)?.output)
}

/// `rotate` with arrays (`[ixx, iyy, ixy, angle]`), an optional correlation matrix, and the
/// gradient of each output. The value at angle 0 is the input (as the plain call); the formula
/// is smooth there, so there is no seam.
///
/// # Usage
///
/// Use for arrays of values and standard deviations, an optional correlation matrix (identity when `None`) and the full gradient, also for an exact input (standard deviation 0).
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::transform::rotate_propagate;
/// let p = rotate_propagate([5.0_f64, 2.0, 0.5, 0.0], [0.0; 4], None)?;
/// assert_eq!(p.gradient[0][0], 1.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`rotate_u`] is the other form; [`rotate`] is the plain call.
///
/// # References
///
/// Same method as `rotate`.
pub fn rotate_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<MomentsPropagated<T, 4>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["ixx", "iyy", "ixy", "angle"])?;
    let plain = rotate(
        Moments {
            ixx: values[0],
            iyy: values[1],
            ixy: values[2],
        },
        values[3],
    );
    let (ixx, iyy, ixy, ang) = (p.v[0], p.v[1], p.v[2], p.v[3]);
    let a2 = 2.0 * ang;
    let (s, c) = (libm::sin(a2), libm::cos(a2));
    let half = (ixx - iyy) * 0.5;
    let out_xy = half * s + ixy * c;
    let grads = [
        [0.5 + 0.5 * c, 0.5 - 0.5 * c, -s, -2.0 * out_xy],
        [0.5 - 0.5 * c, 0.5 + 0.5 * c, s, 2.0 * out_xy],
        [0.5 * s, -0.5 * s, c, 2.0 * (half * c - ixy * s)],
    ];
    Ok(moments_out(plain, grads, &p))
}

/// The outputs of an uncertain `principal`: each is available or has a reason.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct UncertainPrincipal<T> {
    /// The larger principal moment.
    pub i1: Field<T>,
    /// The smaller principal moment.
    pub i2: Field<T>,
    /// The angle of the first principal axis.
    pub theta: Field<T>,
}

/// The result of `principal_propagate`: the outputs and the gradient of each output
/// (`i1`, `i2`, `theta`) over the inputs `ixx, iyy, ixy`. An unavailable output has NaN gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct PrincipalPropagated<T> {
    /// The outputs.
    pub output: UncertainPrincipal<T>,
    /// `gradient[k][i]`: derivative of output k with respect to input i.
    pub gradient: [[T; 3]; 3],
}

/// `principal` with uncertain inputs, in the order `ixx, iyy, ixy`.
///
/// # Usage
///
/// Use when the moments are measured. The value of each output has the same bits as the plain
/// result. `theta` is unavailable at the jump (`ixx < iyy` with `ixy` within 2 standard
/// deviations of 0, or `ixx = iyy` and `ixy = 0`); `i1` and `i2` have the warning `near_limit`
/// on `ixx` near the cone at `ixx = iyy`, `ixy = 0`.
///
/// # Errors
/// [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::transform::principal_u;
/// use ricemath_sections::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s);
/// let r = principal_u(m(5.0_f64, 0.1)?, m(2.0, 0.1)?, m(0.5, 0.05)?)?;
/// assert!(r.i1?.std_dev > 0.0);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`principal_propagate`] is the other form; [`principal`] is the plain call.
///
/// # References
///
/// Same method as `principal`.
pub fn principal_u<T: Float>(
    ixx: Measured<T>,
    iyy: Measured<T>,
    ixy: Measured<T>,
) -> Result<UncertainPrincipal<T>, UncertainError> {
    let ms = [ixx, iyy, ixy];
    Ok(principal_propagate(ms.map(|m| m.value()), ms.map(|m| m.std_dev()), None)?.output)
}

/// `principal` with arrays (`[ixx, iyy, ixy]`), an optional correlation matrix, and the gradient
/// of each output (see [`PrincipalPropagated`]).
///
/// # Usage
///
/// Use for arrays, a correlation matrix (identity when `None`) and the full gradient, also for
/// an exact input (standard deviation 0). Seams: `theta` jumps by pi where `ixy = 0` and
/// `ixx < iyy`; it is unavailable when `ixy` is within 2 standard deviations of 0 there, and at
/// `ixx = iyy`, `ixy = 0`. At the cone `ixx = iyy`, `ixy = 0` the outputs `i1` and `i2` have a
/// corner: they get the warning `near_limit` on `ixx` when `r` is within 2 standard deviations of 0.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`].
///
/// # Examples
///
/// ```
/// use ricemath_sections::transform::principal_propagate;
/// let p = principal_propagate([5.0_f64, 2.0, 0.0], [0.0; 3], None)?;
/// assert_eq!(p.gradient[0][0], 1.0); // d i1 / d ixx
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
///
/// # See also
///
/// [`principal_u`] is the other form; [`principal`] is the plain call.
///
/// # References
///
/// Same method as `principal`.
pub fn principal_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<PrincipalPropagated<T>, UncertainError> {
    let p = prep(&values, &std_dev, corr, ["ixx", "iyy", "ixy"])?;
    let plain = principal(Moments {
        ixx: values[0],
        iyy: values[1],
        ixy: values[2],
    });
    let (d, c) = (p.v[0] - p.v[1], p.v[2]);
    let r = libm::hypot(d * 0.5, c);
    // r = 0 is the cone: take the symmetric subgradient 0 for the r part.
    let (gr_d, gr_c) = if r > 0.0 {
        (d * 0.25 / r, c / r)
    } else {
        (0.0, 0.0)
    };
    let g1 = [0.5 + gr_d, 0.5 - gr_d, gr_c];
    let g2 = [0.5 - gr_d, 0.5 + gr_d, -gr_c];
    let q = d * d + 4.0 * c * c;
    let g3 = [c / q, -c / q, -d / q];
    // The corner: r within 2 standard deviations of 0 (uncertainty of d/2 and c, as given).
    let sd_dc = libm::sqrt(
        variance(&[0.5, -0.5, 0.0], &p.sd, p.r.as_ref())
            + variance(&[0.0, 0.0, 1.0], &p.sd, p.r.as_ref()),
    );
    let corner = r - 2.0 * sd_dc <= 0.0;
    let warn = if corner {
        Some(crate::uncertain::near("ixx"))
    } else {
        None
    };
    // The jump of theta: ixy within 2 sd of 0 while ixx < iyy, or the origin of the cone.
    let jump = q == 0.0 || (d < 0.0 && p.sd[2] > 0.0 && c.abs() - 2.0 * p.sd[2] <= 0.0);
    let theta = if jump {
        Err(Unavailable {
            reason: "theta jumps by pi where ixy = 0 and ixx < iyy, and is undefined at ixx = iyy, ixy = 0",
        })
    } else {
        finish(plain.theta, std_of(&g3, &p), None)
    };
    let nan = T::from_f64(f64::NAN);
    let g3t = if theta.is_ok() {
        g3.map(T::from_f64)
    } else {
        [nan; 3]
    };
    Ok(PrincipalPropagated {
        output: UncertainPrincipal {
            i1: finish(plain.i1, std_of(&g1, &p), warn),
            i2: finish(plain.i2, std_of(&g2, &p), warn),
            theta,
        },
        gradient: [g1.map(T::from_f64), g2.map(T::from_f64), g3t],
    })
}

#[rustfmt::skip]
#[path = "generated/transform.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{Moments, principal, rotate, shift};

    #[test]
    fn rotation_keeps_the_invariants() {
        let m = Moments {
            ixx: 5.0_f64,
            iyy: 2.0,
            ixy: 1.5,
        };
        for k in 0..12 {
            let r = rotate(m, 0.3 * f64::from(k));
            assert!((r.ixx + r.iyy - 7.0).abs() < 1e-14);
            let p0 = principal(m);
            let p1 = principal(r);
            assert!((p0.i1 - p1.i1).abs() < 1e-14 && (p0.i2 - p1.i2).abs() < 1e-14);
        }
        let p = principal(m);
        let r = rotate(m, p.theta);
        assert!((r.ixx - p.i1).abs() < 1e-14 && r.ixy.abs() < 1e-14);
    }

    #[test]
    fn principal_axes_of_a_diagonal_tensor() {
        let p = principal(Moments {
            ixx: 1.0_f32,
            iyy: 4.0,
            ixy: 0.0,
        });
        assert_eq!((p.i1, p.i2), (4.0, 1.0));
        assert_eq!(p.theta, core::f32::consts::FRAC_PI_2);
        let p = principal(Moments {
            ixx: 1.0_f64,
            iyy: 1.0,
            ixy: -0.0,
        });
        assert_eq!((p.i1, p.i2, p.theta), (1.0, 1.0, 0.0));
        // The angle -pi/2 is not in the range: the same axis is given as +pi/2.
        let p = principal(Moments {
            ixx: 1.0_f64,
            iyy: 4.0,
            ixy: 1e-30,
        });
        assert_eq!(p.theta, core::f64::consts::FRAC_PI_2);
    }

    #[test]
    fn rotate_by_zero_is_bit_for_bit_identity() {
        let samples_f64 = [
            Moments {
                ixx: 5.0_f64,
                iyy: 2.0,
                ixy: 1.5,
            },
            Moments {
                ixx: 1.0_f64 / 3.0,
                iyy: 2.0 / 7.0,
                ixy: -0.1,
            },
            Moments {
                ixx: 1e-300_f64,
                iyy: 1e300,
                ixy: -0.0,
            },
        ];
        for m in samples_f64 {
            let r = rotate(m, 0.0_f64);
            assert_eq!(r.ixx.to_bits(), m.ixx.to_bits());
            assert_eq!(r.iyy.to_bits(), m.iyy.to_bits());
            assert_eq!(r.ixy.to_bits(), m.ixy.to_bits());
        }
        let samples_f32 = [
            Moments {
                ixx: 5.0_f32,
                iyy: 2.0,
                ixy: 1.5,
            },
            Moments {
                ixx: 1.0_f32 / 3.0,
                iyy: 2.0 / 7.0,
                ixy: -0.1,
            },
            Moments {
                ixx: 1e-30_f32,
                iyy: 1e30,
                ixy: -0.0,
            },
        ];
        for m in samples_f32 {
            let r = rotate(m, 0.0_f32);
            assert_eq!(r.ixx.to_bits(), m.ixx.to_bits());
            assert_eq!(r.iyy.to_bits(), m.iyy.to_bits());
            assert_eq!(r.ixy.to_bits(), m.ixy.to_bits());
        }
    }

    #[test]
    fn shift_is_the_parallel_axis_rule() {
        let m = shift(
            Moments {
                ixx: 1.0_f64,
                iyy: 2.0,
                ixy: 0.5,
            },
            4.0,
            2.0,
            -1.0,
        );
        assert_eq!(
            m,
            Moments {
                ixx: 5.0,
                iyy: 18.0,
                ixy: -7.5
            }
        );
    }
}
