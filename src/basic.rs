//! The solid rectangle, the solid circle and the hollow circle (pipe).
//!
//! Written in the seed of the crate. Every shape row copies the form of this module: an input
//! type with checked dimensions (`new`), accessors, and an implementation of [`Shape`] that
//! gives the closed forms to `crate::section::finish`. Source: textbook closed forms of
//! mechanics of materials (`read: none`); the fixtures check them against mpmath (route O)
//! and against the boundary integrals of Green's theorem (route S).

use crate::float::Float;
use crate::input::{Error, check_length, check_wall};
use crate::section::{Local, Section, Shape, finish};

/// A solid rectangle, `width` along x and `height` along y. Bounding box `[0, width] x
/// [0, height]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rectangle<T> {
    width: T,
    height: T,
}

impl<T: Float> Rectangle<T> {
    /// A rectangle with checked dimensions.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"width"` or `"height"`) when a dimension is NaN,
    /// infinite or not greater than 0.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::{Rectangle, Shape};
    /// let s = Rectangle::new(2.0_f64, 6.0)?.section()?;
    /// assert_eq!(s.area, 12.0);
    /// assert_eq!(s.ixx, 36.0); // b h^3 / 12
    /// assert_eq!(s.zpx, Some(18.0)); // b h^2 / 4
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn new(width: T, height: T) -> Result<Self, Error> {
        check_length("width", width)?;
        check_length("height", height)?;
        Ok(Self { width, height })
    }

    /// The width (along x).
    pub fn width(&self) -> T {
        self.width
    }

    /// The height (along y).
    pub fn height(&self) -> T {
        self.height
    }
}

impl<T: Float> Shape<T> for Rectangle<T> {
    /// Area `b h`, `ixx = b h^3 / 12`, `iyy = h b^3 / 12`, `zpx = b h^2 / 4`,
    /// `zpy = h b^2 / 4`, centroid `(b/2, h/2)`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (b, h) = (self.width, self.height);
        let twelve = T::from_f64(12.0);
        let four = T::from_f64(4.0);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: b * h,
            cx: b * T::HALF,
            cy: h * T::HALF,
            ixx: b * h * h * h / twelve,
            iyy: h * b * b * b / twelve,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: b,
            y_min: T::ZERO,
            y_max: h,
            zpx: Some(b * h * h / four),
            zpy: Some(h * b * b / four),
        })
    }
}

/// A solid circle of diameter `diameter`. Bounding box `[0, d] x [0, d]`, centre `(d/2, d/2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle<T> {
    diameter: T,
}

impl<T: Float> Circle<T> {
    /// A circle with a checked diameter.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"diameter"`) when the diameter is NaN, infinite or not
    /// greater than 0.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::{Circle, Shape};
    /// let s = Circle::new(2.0_f64)?.section()?;
    /// assert!((s.area - core::f64::consts::PI).abs() < 1e-15);
    /// assert_eq!(s.zpx, Some(8.0 / 6.0)); // d^3 / 6
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn new(diameter: T) -> Result<Self, Error> {
        check_length("diameter", diameter)?;
        Ok(Self { diameter })
    }

    /// The diameter.
    pub fn diameter(&self) -> T {
        self.diameter
    }
}

impl<T: Float> Shape<T> for Circle<T> {
    /// Area `pi d^2 / 4`, `ixx = iyy = pi d^4 / 64`, `zpx = zpy = d^3 / 6`.
    fn section(&self) -> Result<Section<T>, Error> {
        let d = self.diameter;
        let d2 = d * d;
        let i = T::PI / T::from_f64(64.0) * d2 * d2;
        let zp = d * d * d / T::from_f64(6.0);
        let r = d * T::HALF;
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: T::PI / T::from_f64(4.0) * d * d,
            cx: r,
            cy: r,
            ixx: i,
            iyy: i,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: d,
            y_min: T::ZERO,
            y_max: d,
            zpx: Some(zp),
            zpy: Some(zp),
        })
    }
}

/// A hollow circle (a pipe) of outer diameter `diameter` and wall `thickness`.
/// Bounding box `[0, d] x [0, d]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HollowCircle<T> {
    diameter: T,
    thickness: T,
}

impl<T: Float> HollowCircle<T> {
    /// A pipe with checked dimensions.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"diameter"` or `"thickness"`) when a dimension is NaN,
    /// infinite or not greater than 0, or when the thickness is not less than half of the
    /// diameter.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::{HollowCircle, Shape};
    /// let s = HollowCircle::new(1.0_f64, 0.1)?.section()?;
    /// assert!((s.area - core::f64::consts::PI * 0.09).abs() < 1e-15);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn new(diameter: T, thickness: T) -> Result<Self, Error> {
        check_length("diameter", diameter)?;
        check_length("thickness", thickness)?;
        check_wall("thickness", thickness, diameter)?;
        Ok(Self {
            diameter,
            thickness,
        })
    }

    /// The outer diameter.
    pub fn diameter(&self) -> T {
        self.diameter
    }

    /// The wall thickness.
    pub fn thickness(&self) -> T {
        self.thickness
    }
}

impl<T: Float> Shape<T> for HollowCircle<T> {
    /// The factored forms (no difference of fourth powers, design point S7): with the inner
    /// diameter `di = d - 2t`, area `pi t (d - t)`, `ixx = iyy = pi/16 t (d - t) (d^2 + di^2)`,
    /// `zpx = zpy = t (d^2 + d di + di^2) / 3`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (d, t) = (self.diameter, self.thickness);
        let di = d - (t + t);
        let dm = d - t;
        let i = T::PI / T::from_f64(16.0) * t * dm * (d * d + di * di);
        let zp = t * (d * d + d * di + di * di) / T::from_f64(3.0);
        let r = d * T::HALF;
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: T::PI * t * dm,
            cx: r,
            cy: r,
            ixx: i,
            iyy: i,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: d,
            y_min: T::ZERO,
            y_max: d,
            zpx: Some(zp),
            zpy: Some(zp),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Circle, HollowCircle, Rectangle};
    use crate::input::Error;
    use crate::section::Shape;

    #[test]
    fn values_and_errors() {
        let s = Rectangle::new(3.0_f64, 2.0).unwrap().section().unwrap();
        assert_eq!((s.area, s.ixx, s.iyy, s.ixy), (6.0, 2.0, 4.5, 0.0));
        assert_eq!(
            (s.i1, s.i2, s.theta),
            (4.5, 2.0, core::f64::consts::FRAC_PI_2)
        );
        assert!(matches!(
            Rectangle::new(0.0_f64, 1.0),
            Err(Error::InvalidInput { name: "width", .. })
        ));
        assert!(Circle::new(f32::NAN).is_err());
        assert!(matches!(
            HollowCircle::new(1.0_f64, 0.5),
            Err(Error::InvalidInput {
                name: "thickness",
                ..
            })
        ));
        assert!(matches!(
            Rectangle::new(1e30_f32, 1e30).unwrap().section(),
            Err(Error::OutOfRange { .. })
        ));
    }
}
