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
