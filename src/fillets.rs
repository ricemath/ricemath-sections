//! Exact circular root additions to sharp channel, tee and angle sections.
//!
//! Derivation (square minus quarter disc; read: none, locator: missing): in
//! coordinates u,v directed from a reentrant corner into the void, the added
//! region is a square of side r minus the quarter disc centred at (r,r).
//! Put a = 1 - pi/4. Area is A = a r². In coordinates r-u,r-v the
//! first moments are r³(1/2 - 1/3) = r³/6; second moments are
//! r⁴(1/3 - pi/16); product moment is r⁴(1/4 - 1/8) = r⁴/8.
//! Thus q = r - r/(6a), J = r⁴(1/3 - pi/16 - 1/(36a)),
//! K = r⁴(1/8 - 1/(36a)). The centroid is (q,q), central moments
//! J,J,K. Reflection changes the product's sign. Sum these positive parts
//! and the sharp section about their combined centroid by the parallel-axis rule.
//! All operations use the caller's float type. No fitted constants are used.
//! Positive radii currently return no plastic moduli; zero returns the sharp
//! section including its plastic moduli, bit for bit. No torsion model is added.

use crate::float::Float;
use crate::input::{Error, check_finite, check_less};
use crate::section::{Local, Section, Shape, finish};

/// A channel, tee or angle with circular roots, constructed by their `filleted` methods.
///
/// Lengths use one caller unit, area unit², moments unit⁴ and elastic moduli unit³.
/// The bounding-box origin is unchanged. Properties are evaluated at construction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filleted<T> {
    section: Section<T>,
}

impl<T: Float> Filleted<T> {
    /// Returns the precomputed geometric properties.
    ///
    /// # Usage
    /// Area has unit², second moments unit⁴, and elastic moduli unit³.
    /// Positive radii have `zpx = zpy = None`.
    /// # Errors
    /// None here; constructors check input and result ranges.
    /// # Examples
    /// ```
    /// use ricemath_sections::channel_tee::Channel;
    /// let s = Channel::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?.section()?;
    /// assert!(s.area > 16.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`crate::channel_tee::Channel::filleted`], [`crate::angle_z::Angle::filleted`].
    pub fn section(&self) -> Result<Section<T>, Error> {
        Ok(self.section)
    }
}

impl<T: Float> Shape<T> for Filleted<T> {
    fn section(&self) -> Result<Section<T>, Error> {
        self.section()
    }
}

pub(crate) fn nonnegative<T: Float>(name: &'static str, value: T) -> Result<(), Error> {
    check_finite(name, value)?;
    if value < T::ZERO {
        return Err(Error::InvalidInput { name, reason: "must be nonnegative" });
    }
    Ok(())
}

pub(crate) fn check_radius<T: Float>(r: T, x_clear: T, y_clear: T) -> Result<(), Error> {
    nonnegative("root_radius", r)?;
    check_less("root_radius", r, x_clear)?;
    check_less("root_radius", r, y_clear)
}

pub(crate) fn add<T: Float>(base: Section<T>, r: T, roots: &[(T, T, T, T)]) -> Result<Filleted<T>, Error> {
    if r == T::ZERO { return Ok(Filleted { section: base }); }
    let a = T::ONE - T::PI / T::from_f64(4.0);
    let area = a * r * r;
    let q = r * (T::ONE - T::ONE / (T::from_f64(6.0) * a));
    let r4 = r * r * r * r;
    let j = r4 * (T::ONE / T::from_f64(3.0) - T::PI / T::from_f64(16.0)
        - T::ONE / (T::from_f64(36.0) * a));
    let k = r4 * (T::ONE / T::from_f64(8.0) - T::ONE / (T::from_f64(36.0) * a));
    let mut total = base.area;
    let (mut mx, mut my) = (T::ZERO, T::ZERO);
    for &(x, y, sx, sy) in roots {
        total += area;
        mx += area * (x + sx * q - base.cx);
        my += area * (y + sy * q - base.cy);
    }
    let (dx, dy) = (mx / total, my / total);
    let (cx, cy) = (base.cx + dx, base.cy + dy);
    let mut ixx = base.ixx + base.area * dy * dy;
    let mut iyy = base.iyy + base.area * dx * dx;
    let mut ixy = base.ixy + base.area * dx * dy;
    for &(x, y, sx, sy) in roots {
        let (px, py) = (x + sx * q - cx, y + sy * q - cy);
        ixx = ixx + j + area * py * py;
        iyy = iyy + j + area * px * px;
        ixy = ixy + sx * sy * k + area * px * py;
    }
    let section = finish(Local {
        area: total, cx, cy, ixx, iyy, ixy, ox: T::ZERO, oy: T::ZERO,
        x_min: T::ZERO, x_max: base.c_left + base.c_right,
        y_min: T::ZERO, y_max: base.c_bottom + base.c_top,
        zpx: None, zpy: None,
    })?;
    Ok(Filleted { section })
}
