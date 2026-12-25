//! The circular sector and the semicircle.
//!
//! A sector is symmetric about the vertical line through its centre. A semicircle is that
//! sector with half angle `pi/2`, flat side down. Source: textbook closed forms of
//! mechanics of materials (`read: none`); the fixtures check them against mpmath (route O)
//! and against boundary integrals (solid) or polar double integrals (annular), route S.

use crate::float::Float;
use crate::input::{Error, check_length};
use crate::section::{Local, Section, Shape, finish};

/// `x - sin x`. Below 1 the direct difference cancels, so use the series of design point
/// S7: `x^3/6 (1 - x^2/20 (1 - x^2/42 (1 - ...)))`, factors `1/((2 n)(2 n + 1))`, `n` from
/// 9 down to 2, in Horner form.
fn x_minus_sin<T: Float>(x: T) -> T {
    if x < T::ONE {
        let x2 = x * x;
        let mut acc = T::ONE;
        for n in (2_u32..=9).rev() {
            let den = T::from_u32(2 * n * (2 * n + 1));
            acc = T::ONE - x2 / den * acc;
        }
        x * x2 / T::from_f64(6.0) * acc
    } else {
        x - x.sin()
    }
}

/// A circular sector of radius `radius` and half angle `half_angle` (radians), symmetric
/// about the vertical line through its centre, the arc opening upward.
///
/// The lower-left corner of the bounding box is the origin. For a solid sector the centre lies on the bottom
/// edge when the half angle is at most `pi/2`, and above that edge when the half angle is
/// larger (the bottom is then below the centre, before the move to the origin). The half
/// width is the radius when the half angle is at least `pi/2`, otherwise `R sin(half_angle)`.
///
/// With half angle `a` and radius `R`: area `a R^2`, the centroid a distance
/// `2 R sin(a) / (3 a)` above the centre, `ixx = R^4/8 (2 a + sin(2 a)) - A yb^2`,
/// `iyy = R^4/8 (2 a - sin(2 a))` (the series for `2 a < 1`), `zpy = 4 R^3 sin^2(a/2) / 3`.
/// `zpx` is `None` (no closed form in this crate).
///
/// [`Self::annular`] removes the concentric sector of inner radius `r`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircularSector<T> {
    radius: T,
    inner_radius: T,
    half_angle: T,
}

impl<T: Float> CircularSector<T> {
    /// A sector with a checked radius and half angle.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for a pie slice; use [`Semicircle`] for a half disc, and
    /// [`CircularSegment`](crate::CircularSegment) for a cap cut off by a chord.
    /// `radius`: finite, greater than 0, any one length unit. `half_angle`: radians, in `(0, pi]`.
    /// Common mistakes: giving degrees, or the full opening angle instead of half of it.
    /// `zpx` is `None`. In `f32`, very large or small radii make `section()` return `OutOfRange`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] (name `"radius"`) when the radius is NaN, infinite or not
    /// greater than 0. Name `"half_angle"` when the half angle is NaN, infinite, not
    /// greater than 0, or greater than pi.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{CircularSector, Shape};
    /// let s = CircularSector::new(1.0_f64, core::f64::consts::FRAC_PI_2)?.section()?;
    /// assert!((s.area - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
    /// assert!(s.zpx.is_none());
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Semicircle::new`] (half angle `pi/2`, from a diameter),
    /// [`CircularSegment`](crate::CircularSegment) (bounded by a chord), [`Circle`](crate::Circle).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#circularsectornew`.
    pub fn new(radius: T, half_angle: T) -> Result<Self, Error> {
        check_length("radius", radius)?;
        if half_angle.is_finite() && half_angle > T::ZERO && half_angle <= T::PI {
            Ok(Self {
                radius,
                inner_radius: T::ZERO,
                half_angle,
            })
        } else {
            Err(Error::InvalidInput {
                name: "half_angle",
                reason: "must be finite, greater than 0 and at most pi",
            })
        }
    }

    /// A sector of a ring with checked outer and inner radii.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for a curved plate, or a half tube when `half_angle = pi/2`.
    /// Radii use one length unit; the half angle is in radians in `(0, pi]`; `zpx` is `None`.
    ///
    /// # Errors
    /// Checks `radius` and `half_angle` as in [`Self::new`] first, then returns
    /// [`Error::InvalidInput`] with name `"inner_radius"` unless finite and in `(0, radius)`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{circular::CircularSector, Shape};
    /// let s = CircularSector::annular(2.0_f64, 1.0, 1.0)?.section()?;
    /// assert_eq!(s.area, 3.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::new`] (solid sector), [`Self::inner_radius`] (checked inner radius).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#circularsectorannular`.
    pub fn annular(radius: T, inner_radius: T, half_angle: T) -> Result<Self, Error> {
        let mut sector = Self::new(radius, half_angle)?;
        check_length("inner_radius", inner_radius)?;
        if inner_radius >= radius {
            return Err(Error::InvalidInput {
                name: "inner_radius",
                reason: "must be less than radius",
            });
        }
        sector.inner_radius = inner_radius;
        Ok(sector)
    }

    /// The inner radius; zero for a solid sector.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    /// Read back the checked inner radius in the input length unit.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::circular::CircularSector;
    /// assert_eq!(CircularSector::annular(2.0_f64, 1.0, 1.0)?.inner_radius(), 1.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::annular`] (ring sector), [`Self::radius`] (outer radius).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#circularsector-accessors`.
    pub fn inner_radius(&self) -> T {
        self.inner_radius
    }

    /// The radius.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    /// Use to read back the checked radius, in the length unit you gave (not a diameter).
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::CircularSector;
    /// assert_eq!(CircularSector::new(2.0_f64, 1.0)?.radius(), 2.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::half_angle`] (the other input), [`Semicircle::diameter`] (a diameter instead).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#circularsector-accessors`.
    pub fn radius(&self) -> T {
        self.radius
    }

    /// The half angle, in radians: the angle between the axis of symmetry and one straight
    /// edge.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    /// Use to read back the checked half angle. The full opening angle is two times this value;
    /// it is in radians, not degrees.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::CircularSector;
    /// assert_eq!(CircularSector::new(2.0_f64, 1.0)?.half_angle(), 1.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::radius`] (the other input), [`Self::new`] (the valid range).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#circularsector-accessors`.
    pub fn half_angle(&self) -> T {
        self.half_angle
    }
}

impl<T: Float> Shape<T> for CircularSector<T> {
    /// Area `a R^2`, centroidal `ixx` and `iyy` as in the spec, `zpy = 4 R^3 sin^2(a/2) / 3`,
    /// `zpx` none. Annular sectors use the factored radial differences documented above.
    /// The solid order of operations is that of `circular_sector` in the oracle.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (r, a) = (self.radius, self.half_angle);
        let two = T::TWO;
        let three = T::from_f64(3.0);
        let eight = T::from_f64(8.0);
        if self.inner_radius > T::ZERO {
            let inner = self.inner_radius;
            let diff = r - inner;
            let sum = r + inner;
            let squares = r * r + inner * inner;
            let radial = r * r + r * inner + inner * inner;
            let area = a * diff * sum;
            let yb = two * a.sin() * radial / (three * a * sum);
            let fourth = diff * sum * squares / eight;
            let ixx = fourth * (two * a + (two * a).sin()) - area * yb * yb;
            let iyy = fourth * x_minus_sin(two * a);
            let half_pi = T::PI / two;
            let xw = if a >= half_pi { r } else { r * a.sin() };
            let y_min = if a <= half_pi {
                inner * a.cos()
            } else {
                r * a.cos()
            };
            let sh = (a / two).sin();
            return finish(Local {
                ox: T::ZERO,
                oy: T::ZERO,
                area,
                cx: xw,
                cy: yb - y_min,
                ixx,
                iyy,
                ixy: T::ZERO,
                x_min: T::ZERO,
                x_max: two * xw,
                y_min: T::ZERO,
                y_max: r - y_min,
                zpx: None,
                zpy: Some(two * two * diff * radial * sh * sh / three),
            });
        }
        let area = a * r * r;
        let q = two * r * r * r * a.sin() / three;
        let yb = q / area;
        let s2 = (two * a).sin();
        let r4 = r * r * r * r;
        let ixx_o = r4 / eight * (two * a + s2);
        let iyy = r4 / eight * x_minus_sin(two * a);
        let ixx = ixx_o - area * yb * yb;
        let half_pi = T::PI / two;
        let xw = if a >= half_pi { r } else { r * a.sin() };
        let c = r * a.cos();
        let y_min = if c < T::ZERO { c } else { T::ZERO };
        let sh = (a / two).sin();
        let zpy = two * (two * r * r * r * sh * sh / three);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area,
            cx: xw,
            cy: yb - y_min,
            ixx,
            iyy,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: two * xw,
            y_min: T::ZERO,
            y_max: r - y_min,
            zpx: None,
            zpy: Some(zpy),
        })
    }
}

/// A semicircle of diameter `diameter`, flat side down. Bounding box `[0, d] x [0, d/2]`.
///
/// With `R = d/2`: area `pi R^2 / 2`, the centroid `4 R / (3 pi)` above the flat side,
/// `ixx = (pi/8 - 8/(9 pi)) R^4`, `iyy = pi R^4 / 8`, `zpy = 2 R^3 / 3`. `zpx` is `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Semicircle<T> {
    diameter: T,
}

impl<T: Float> Semicircle<T> {
    /// A semicircle with a checked diameter.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for a half disc, flat side down; use [`CircularSector`] for other opening angles.
    /// `diameter`: finite, greater than 0, any one length unit.
    /// Common mistake: giving the radius. `zpx` is `None`.
    /// In `f32`, very large or small diameters make `section()` return `OutOfRange`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] (name `"diameter"`) when the diameter is NaN, infinite or
    /// not greater than 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{Semicircle, Shape};
    /// let s = Semicircle::new(2.0_f64)?.section()?;
    /// assert!((s.area - core::f64::consts::PI / 2.0).abs() < 1e-15);
    /// assert_eq!(s.zpy, Some(2.0 / 3.0));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`CircularSector::new`] (any half angle, from a radius),
    /// [`CircularSegment`](crate::CircularSegment) (any cap), [`Circle`](crate::Circle) (full disc).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#semicirclenew`.
    pub fn new(diameter: T) -> Result<Self, Error> {
        check_length("diameter", diameter)?;
        Ok(Self { diameter })
    }

    /// The diameter of the flat side.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    /// Use to read back the checked diameter, in the length unit you gave (not a radius).
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::Semicircle;
    /// assert_eq!(Semicircle::new(2.0_f64)?.diameter(), 2.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::new`] (the checked input), [`CircularSector::radius`] (a radius instead).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/circular.md#semicircle-accessors`.
    pub fn diameter(&self) -> T {
        self.diameter
    }
}

impl<T: Float> Shape<T> for Semicircle<T> {
    /// Area `pi R^2 / 2`, `ixx = (pi/8 - 8/(9 pi)) R^4`, `iyy = pi R^4 / 8`,
    /// `zpy = 2 R^3 / 3`, `zpx` none. The order of operations is that of `semicircle` in
    /// the oracle.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let d = self.diameter;
        let r = d / T::TWO;
        let r4 = r * r * r * r;
        let eight = T::from_f64(8.0);
        let nine = T::from_f64(9.0);
        let area = T::PI * r * r / T::TWO;
        let yb = T::from_f64(4.0) * r / (T::from_f64(3.0) * T::PI);
        let ixx = (T::PI / eight - eight / (nine * T::PI)) * r4;
        let iyy = T::PI * r4 / eight;
        let zpy = T::TWO * r * r * r / T::from_f64(3.0);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area,
            cx: r,
            cy: yb,
            ixx,
            iyy,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: d,
            y_min: T::ZERO,
            y_max: r,
            zpx: None,
            zpy: Some(zpy),
        })
    }
}
