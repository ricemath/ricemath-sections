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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for a solid rectangle aligned with x and y; use
    /// [`crate::HollowRectangle::new`] for a rectangular tube. `width` and `height`
    /// are finite, positive lengths in one unit. Width is along x and height
    /// along y; swapping them exchanges the corresponding second moments.
    /// Zero dimensions do not represent a valid section.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"width"` or `"height"`) when a dimension is NaN,
    /// infinite or not greater than 0. Width is checked before height.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::{Rectangle, Shape};
    /// let s = Rectangle::new(2.0_f64, 6.0)?.section()?;
    /// assert_eq!(s.area, 12.0);
    /// assert_eq!(s.ixx, 36.0);
    /// assert_eq!(s.zpx, Some(18.0));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::HollowRectangle::new`] constructs a tube; [`Shape::section`] computes section properties.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#rectanglenew`.
    pub fn new(width: T, height: T) -> Result<Self, Error> {
        check_length("width", width)?;
        check_length("height", height)?;
        Ok(Self { width, height })
    }

    /// The width (along x).
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the x extent in the input length unit. The result is finite and
    /// positive. Use [`Self::height`] for the y extent; this is a length, not area.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Rectangle;
    /// let shape = Rectangle::new(2.0_f64, 6.0).unwrap();
    /// assert_eq!(shape.width(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::height`] reads the y extent; [`Shape::section`] computes area and moments.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#rectangle-accessors`.
    pub fn width(&self) -> T {
        self.width
    }

    /// The height (along y).
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the y extent in the input length unit. The result is finite and
    /// positive. Use [`Self::width`] for the x extent; do not interchange the axes.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Rectangle;
    /// let shape = Rectangle::new(2.0_f64, 6.0).unwrap();
    /// assert_eq!(shape.height(), 6.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::width`] reads the x extent; [`Shape::section`] computes area and moments.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#rectangle-accessors`.
    pub fn height(&self) -> T {
        self.height
    }
}

impl<T: Float> Shape<T> for Rectangle<T> {
    /// Area `b h`, `ixx = b h^3 / 12`, `iyy = h b^3 / 12`, `zpx = b h^2 / 4`,
    /// `zpy = h b^2 / 4`, centroid `(b/2, h/2)`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for a solid circular section; use [`HollowCircle::new`] for a pipe.
    /// `diameter` is a finite, positive length in your chosen unit. Pass the
    /// full diameter, not the radius; zero diameter is invalid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"diameter"`) when the diameter is NaN,
    /// infinite or not greater than 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::{Circle, Shape};
    /// let s = Circle::new(2.0_f64)?.section()?;
    /// assert_eq!(s.cx, 1.0);
    /// assert_eq!(s.zpx, Some(8.0 / 6.0));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`HollowCircle::new`] constructs a pipe; [`Shape::section`] computes section properties.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#circlenew`.
    pub fn new(diameter: T) -> Result<Self, Error> {
        check_length("diameter", diameter)?;
        Ok(Self { diameter })
    }

    /// The diameter.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the full circle diameter in the input length unit. The result is
    /// finite and positive. It is not the radius; use [`Shape::section`] for area
    /// and moments rather than treating this length as a section property.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Circle;
    /// let shape = Circle::new(2.0_f64).unwrap();
    /// assert_eq!(shape.diameter(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] checks a diameter; [`HollowCircle::diameter`] reads a pipe outer diameter.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#circle-accessors`.
    pub fn diameter(&self) -> T {
        self.diameter
    }
}

impl<T: Float> Shape<T> for Circle<T> {
    /// Area `pi d^2 / 4`, `ixx = iyy = pi d^4 / 64`, `zpx = zpy = d^3 / 6`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for a circular tube; use [`Circle::new`] for a solid circle.
    /// `diameter` is the outer diameter and `thickness` the radial wall thickness,
    /// both finite, positive lengths in one unit, with `thickness < diameter / 2`.
    /// Do not pass an inner diameter or a radius. Zero wall thickness and a wall
    /// reaching the centre are invalid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"diameter"` or `"thickness"`) when a dimension
    /// is NaN, infinite or not greater than 0, checked in parameter order; also
    /// when `thickness >= diameter / 2` (named `"thickness"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::{HollowCircle, Shape};
    /// let pipe = HollowCircle::new(1.0_f64, 0.1)?;
    /// assert_eq!(pipe.diameter(), 1.0);
    /// let s = pipe.section()?;
    /// assert_eq!(s.cx, 0.5);
    /// assert_eq!(s.ixx, s.iyy);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Circle::new`] constructs a solid circle; [`Shape::section`] computes section properties.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#hollowcirclenew`.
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
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the full outer diameter in the input length unit. It is finite,
    /// positive, and greater than twice [`Self::thickness`]. This is neither
    /// the inner diameter nor the radius; use [`Self::thickness`] for the wall.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::HollowCircle;
    /// let shape = HollowCircle::new(1.0_f64, 0.1).unwrap();
    /// assert_eq!(shape.diameter(), 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::thickness`] reads radial wall thickness; [`Circle::diameter`] reads a solid diameter.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#hollowcircle-accessors`.
    pub fn diameter(&self) -> T {
        self.diameter
    }

    /// The wall thickness.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the radial wall thickness in the input length unit. It is finite,
    /// positive, and less than half [`Self::diameter`]. The wall occurs on both
    /// sides of a diameter; do not mistake this for the diameter difference.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::HollowCircle;
    /// let shape = HollowCircle::new(1.0_f64, 0.1).unwrap();
    /// assert_eq!(shape.thickness(), 0.1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::diameter`] reads the outer diameter; [`Self::new`] checks the wall dimensions.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/basic.md#hollowcircle-accessors`.
    pub fn thickness(&self) -> T {
        self.thickness
    }
}

impl<T: Float> Shape<T> for HollowCircle<T> {
    /// The factored forms (no difference of fourth powers, design point S7): with the inner
    /// diameter `di = d - 2t`, area `pi t (d - t)`, `ixx = iyy = pi/16 t (d - t) (d^2 + di^2)`,
    /// `zpx = zpy = t (d^2 + d di + di^2) / 3`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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
