//! The circular segment (the area between a horizontal chord and its arc).
//!
//! For a half angle of at most `pi/2` the area, the centroid and the second moments come
//! from vertical strips and a 16-point Gauss-Legendre rule, because the closed forms cancel
//! there (design point S7). Above `pi/2` they are the closed forms. `zpy` has a closed form
//! for every half angle; `zpx` is `None`.
//!
//! Frame: the centre of the circle is the origin, the chord is at `y = R cos a` and the arc
//! runs from `pi/2 - a` to `pi/2 + a`, then the section is moved so the lower-left corner of
//! the bounding box is the origin. Source: textbook closed forms (`read: none`).

use crate::float::Float;
use crate::input::{Error, check_length};
use crate::section::{Local, Section, Shape, finish};

/// Positive nodes and weights of the 16-point Gauss-Legendre rule. Each pair `(x, w)`
/// stands for the nodes `+x` and `-x`. The digits are those of `spec/circular_segment.yaml`.
const GL16: [(f64, f64); 8] = [
    (0.095_012_509_837_637_44, 0.189_450_610_455_068_5),
    (0.281_603_550_779_258_9, 0.182_603_415_044_923_58),
    (0.458_016_777_657_227_37, 0.169_156_519_395_002_54),
    (0.617_876_244_402_643_8, 0.149_595_988_816_576_74),
    (0.755_404_408_355_003, 0.124_628_971_255_533_88),
    (0.865_631_202_387_831_8, 0.095_158_511_682_492_79),
    (0.944_575_023_073_232_6, 0.062_253_523_938_647_894),
    (0.989_400_934_991_649_9, 0.027_152_459_411_754_096),
];

/// A circular segment of radius `radius` and half angle `half_angle` (radians).
///
/// Bounding box `[0, 2 xw] x [0, 2 R sin^2(a/2)]`, with `xw = R` when `a >= pi/2` and
/// `xw = R sin a` otherwise. The centroid lies on the axis of symmetry, `cx = xw`, and
/// `cy` is the distance from the chord up to the centroid.
///
/// # Example
///
/// ```
/// use ricemath_sections::segment::CircularSegment;
/// use ricemath_sections::Shape;
/// let s = CircularSegment::new(1.0_f64, 2.0)?.section()?;
/// assert!(s.area > 2.0);
/// assert!(s.zpx.is_none());
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircularSegment<T> {
    radius: T,
    half_angle: T,
}

impl<T: Float> CircularSegment<T> {
    /// A segment with a checked radius and half angle.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for the area between a horizontal chord and its arc; use
    /// [`crate::CircularSector::new`] for the area between two radii and an arc.
    /// Give finite `radius > 0` in one length unit and finite `half_angle` in
    /// radians with `0 < half_angle <= pi`. Pass half the central angle, not
    /// the full angle or degrees; zero is invalid, while pi gives a full disk.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"radius"`) when the radius is NaN, infinite or not
    /// greater than 0. The same error (name `"half_angle"`) when the half angle is NaN,
    /// infinite, not greater than 0, or greater than pi.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::CircularSegment;
    /// let segment = CircularSegment::new(1.0_f64, core::f64::consts::FRAC_PI_2)?;
    /// assert_eq!(segment.radius(), 1.0);
    /// assert_eq!(segment.half_angle(), core::f64::consts::FRAC_PI_2);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::CircularSector::new`] constructs a sector between radii;
    /// [`crate::Semicircle::new`] constructs the half-disk case.
    pub fn new(radius: T, half_angle: T) -> Result<Self, Error> {
        check_length("radius", radius)?;
        if half_angle.is_finite() && half_angle > T::ZERO && half_angle <= T::PI {
            Ok(Self { radius, half_angle })
        } else {
            Err(Error::InvalidInput {
                name: "half_angle",
                reason: "must be finite, greater than 0 and at most pi",
            })
        }
    }

    /// The radius.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the stored circle radius in the constructor's length unit; use
    /// [`Self::half_angle`] for the angular size. The radius is finite and
    /// greater than 0. This is not the diameter or the chord length.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::CircularSegment;
    /// assert_eq!(CircularSegment::new(1.5_f64, 1.0)?.radius(), 1.5);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::half_angle`] returns the angular parameter;
    /// [`Self::new`] checks both input dimensions.
    pub fn radius(&self) -> T {
        self.radius
    }

    /// The half angle, in radians.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read half the central angle, in radians, with `0 < half_angle <= pi`;
    /// use [`Self::radius`] for the length scale. The value is finite. Double it
    /// for the full central angle; do not interpret it as degrees.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::CircularSegment;
    /// assert_eq!(CircularSegment::new(1.0_f64, 1.25)?.half_angle(), 1.25);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::radius`] returns the circle radius;
    /// [`Self::new`] checks the radius and half angle.
    pub fn half_angle(&self) -> T {
        self.half_angle
    }
}

impl<T: Float> Shape<T> for CircularSegment<T> {
    /// Area `A`, centroid above the chord, and centroidal `ixx` and `iyy`.
    ///
    /// For `a <= pi/2`, strips at `x = R sin u` with a 16-point Gauss-Legendre rule: the
    /// strip height over `R` is `2 sin((a + u)/2) sin((a - u)/2)`, then `A = R^2 SA`,
    /// `cy = R (SM/SA)`, `ixx = R^4 SI - A cy^2` and `iyy = R^4 SJ`. Above `pi/2`,
    /// `A = R^2/2 (2 a - sin 2a)`, `cy = yb - R cos a` with `yb = (2 R^3 sin^3 a / 3) / A`,
    /// and the closed second moments of the spec. Both branches use
    /// `zpy = 4 R^3 sin^4(a/2) (2 + cos a) / 3` and `zpx = None`.
    ///
    /// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] when a result is not finite, or a positive result is below the
    /// smallest normal value of the float type.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::segment::CircularSegment;
    /// use ricemath_sections::Shape;
    /// let s = CircularSegment::new(1.0_f64, core::f64::consts::PI)?.section()?;
    /// assert!((s.area - core::f64::consts::PI).abs() < 1e-12);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    fn section(&self) -> Result<Section<T>, Error> {
        let (r, alpha) = (self.radius, self.half_angle);
        let half_pi = T::PI * T::HALF;
        let (area, cy, ixx, iyy) = if alpha <= half_pi {
            strips(r, alpha)
        } else {
            closed(r, alpha)
        };
        let xw = if alpha >= half_pi { r } else { r * alpha.sin() };
        let sh = (alpha / T::TWO).sin();
        let sh2 = sh * sh;
        let four = T::from_f64(4.0);
        let three = T::from_f64(3.0);
        let zpy = four * r * r * r * sh2 * sh2 * (T::TWO + alpha.cos()) / three;
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area,
            cx: xw,
            cy,
            ixx,
            iyy,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: T::TWO * xw,
            y_min: T::ZERO,
            y_max: T::TWO * r * sh2,
            zpx: None,
            zpy: Some(zpy),
        })
    }
}

/// Strips for a half angle of at most `pi/2`: `(area, centroid above the chord, ixx, iyy)`.
fn strips<T: Float>(r: T, alpha: T) -> (T, T, T, T) {
    let two = T::TWO;
    let three = T::from_f64(3.0);
    let half = T::HALF;
    let mut sa = T::ZERO;
    let mut sm = T::ZERO;
    let mut si = T::ZERO;
    let mut sj = T::ZERO;
    for (x, w) in GL16 {
        let u = alpha * T::from_f64(x);
        let cu = u.cos();
        let su = u.sin();
        // cos u - cos a, as a product, so a small half angle does not cancel.
        let h = two * ((alpha + u) * half).sin() * ((alpha - u) * half).sin();
        let f = T::from_f64(w) * alpha * cu;
        sa += two * f * h;
        sm += f * h * h;
        si += two * f * h * h * h / three;
        sj += two * f * su * su * h;
    }
    let r2 = r * r;
    let area = r2 * sa;
    let cb = r * (sm / sa);
    let r4 = r2 * r2;
    (area, cb, r4 * si - area * cb * cb, r4 * sj)
}

/// Closed forms for a half angle above `pi/2`: `(area, centroid above the chord, ixx, iyy)`.
fn closed<T: Float>(r: T, alpha: T) -> (T, T, T, T) {
    let two = T::TWO;
    let three = T::from_f64(3.0);
    let six = T::from_f64(6.0);
    let eight = T::from_f64(8.0);
    let sa = alpha.sin();
    let ca = alpha.cos();
    let s2 = (two * alpha).sin();
    let r2 = r * r;
    let r4 = r2 * r2;
    let area = r2 / two * (two * alpha - s2);
    let q = two * r2 * r * sa * sa * sa / three;
    let yb = q / area;
    let ixx_o = r4 / eight * (two * alpha + s2) - r4 * sa * ca * ca * ca / two;
    let iyy = r4 / eight * (two * alpha - s2) - r4 * ca * sa * sa * sa / six;
    (area, yb - r * ca, ixx_o - area * yb * yb, iyy)
}
