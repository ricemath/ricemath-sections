//! The hollow rectangle, the solid ellipse and the hollow ellipse.
//!
//! `HollowRectangle` sums straight walls and optional quarter annuli as positive parts. `Ellipse`
//! and `HollowEllipse` use the closed forms of their specs. The hollow ellipse uses the factored
//! differences `da = a - ai` and `db = b - bi` (design point S7). Source: textbook closed forms
//! (`read: none`).

use crate::float::Float;
use crate::input::{Error, check_length, check_less, check_wall};
use crate::rects::{Rect, section_of_rects};
use crate::section::{Local, Section, Shape, finish};
use crate::transform::{Moments, principal};

/// One accessor per stored dimension. The three shapes share this definition.
macro_rules! dims {
    ($($name:ident: $doc:literal),+ $(,)?) => {
        $(
            #[doc = $doc]
            /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
            ///
            /// # Usage
            /// Read the stored dimension in the constructor's length unit.
            /// # See also
            /// [`Self::new`], [`Shape::section`].
            pub fn $name(&self) -> T {
                self.$name
            }
        )+
    };
}

/// A hollow rectangle with one wall thickness and sharp or rounded corners.
///
/// Bounding box `[0, width] x [0, height]`. With sharp corners the hole is
/// `[t, b - t] x [t, h - t]`, and the section is the sum of four rectangles, in order: the bottom wall `(0, 0, b, t)`, the top
/// wall `(0, h - t, b, t)`, the left wall `(0, t, t, h - 2 t)` and the right wall
/// `(b - t, t, t, h - 2 t)`. Rounded corners use four shorter walls and four
/// quarter annuli with concentric radii `outer_radius` and `outer_radius - t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HollowRectangle<T> {
    width: T,
    height: T,
    thickness: T,
    outer_radius: T,
}

impl<T: Float> HollowRectangle<T> {
    /// A hollow rectangle with checked dimensions.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for a rectangular tube with uniform walls and sharp corners; use
    /// [`crate::Rectangle::new`] for a solid rectangle. Give outer `width`, outer
    /// `height`, and `thickness` in one length unit, all finite and greater than 0.
    /// The thickness must be less than half of both outer dimensions; equality
    /// is invalid. Do not pass inner dimensions as the outer dimensions.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"width"`, `"height"` or `"thickness"`) when a dimension
    /// is NaN, infinite or not greater than 0, or when the thickness is not less than half of
    /// the width or of the height.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::HollowRectangle;
    /// use ricemath_sections::Shape;
    /// let s = HollowRectangle::new(4.0_f64, 6.0, 1.0)?.section()?;
    /// assert_eq!(s.area, 16.0);
    /// assert_eq!((s.cx, s.cy), (2.0, 3.0));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::Rectangle::new`] constructs a solid rectangle;
    /// [`HollowEllipse::new`] constructs a tube with elliptical boundaries.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/hollow_box_ellipse.md#hollowrectanglenew`.
    pub fn new(width: T, height: T, thickness: T) -> Result<Self, Error> {
        check_length("width", width)?;
        check_length("height", height)?;
        check_length("thickness", thickness)?;
        check_wall("thickness", thickness, width)?;
        check_wall("thickness", thickness, height)?;
        Ok(Self {
            width,
            height,
            thickness,
            outer_radius: T::ZERO,
        })
    }

    /// A hollow rectangle with concentric rounded corners and uniform walls.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Give outer dimensions and radius in one length unit. The inner radius is
    /// `outer_radius - thickness`; both straight wall lengths must be positive.
    /// # Errors
    /// The checks of [`Self::new`] run first. [`Error::InvalidInput`] names
    /// `"outer_radius"` if it is not finite, not greater than the thickness, or
    /// not less than half of both outer dimensions.
    /// # Examples
    /// ```
    /// use ricemath_sections::hollow_box_ellipse::HollowRectangle;
    /// let tube = HollowRectangle::rounded(8.0_f64, 6.0, 0.5, 1.0)?;
    /// assert_eq!(tube.outer_radius(), 1.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`Self::new`] constructs sharp corners; [`Shape::section`] evaluates geometry.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/hollow_box_ellipse.md#hollowrectanglerounded`.
    pub fn rounded(width: T, height: T, thickness: T, outer_radius: T) -> Result<Self, Error> {
        let mut tube = Self::new(width, height, thickness)?;
        check_length("outer_radius", outer_radius)?;
        check_less("outer_radius", thickness, outer_radius)?;
        check_wall("outer_radius", outer_radius, width)?;
        check_wall("outer_radius", outer_radius, height)?;
        tube.outer_radius = outer_radius;
        Ok(tube)
    }

    dims!(
        width: "The outer width (along x).
# Examples
```
let shape = ricemath_sections::HollowRectangle::new(4.0_f64, 3.0, 0.5).expect(\"valid dimensions\");
assert_eq!(shape.width(), 4.0);
```",
        height: "The outer height (along y).
# Examples
```
let shape = ricemath_sections::HollowRectangle::new(4.0_f64, 3.0, 0.5).expect(\"valid dimensions\");
assert_eq!(shape.height(), 3.0);
```",
        outer_radius: "The outer corner radius, or zero for sharp corners.
# Examples
```
let tube = ricemath_sections::hollow_box_ellipse::HollowRectangle::rounded(8.0_f64, 6.0, 0.5, 1.0)?;
assert_eq!(tube.outer_radius(), 1.0);
# Ok::<(), ricemath_sections::Error>(())
```",
        thickness: "The wall thickness.
# Examples
```
let shape = ricemath_sections::HollowRectangle::new(4.0_f64, 3.0, 0.5).expect(\"valid dimensions\");
assert_eq!(shape.thickness(), 0.5);
```",
    );
}

impl<T: Float> Shape<T> for HollowRectangle<T> {
    /// Straight walls and optional quarter annuli about the centroid, including plastic moduli.
    /// [`Error::OutOfRange`] when a result is not finite or a positive result is too small.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (b, h, t) = (self.width, self.height, self.thickness);
        if self.outer_radius > T::ZERO {
            let ro = self.outer_radius;
            let ri = ro - t;
            let four = T::from_f64(4.0);
            let three = T::from_f64(3.0);
            let a = T::PI * t * (ro + ri) / four;
            let s1 = t * (ro * ro + ro * ri + ri * ri) / three;
            let s2 = T::PI * t * (ro + ri) * (ro * ro + ri * ri) / T::from_f64(16.0);
            let dx = b / T::TWO - ro;
            let dy = h / T::TWO - ro;
            let moments = |dim: T, d: T, other: T| {
                let wall_a = four * other * t;
                let offset = (dim - t) / T::TWO;
                let i = wall_a * (offset * offset + t * t / T::from_f64(12.0))
                    + four / three * t * d * d * d
                    + four * (a * d * d + T::TWO * d * s1 + s2);
                let z = wall_a * offset + T::TWO * t * d * d + four * (a * d + s1);
                (i, z)
            };
            let (ixx, zpx) = moments(h, dy, dx);
            let (iyy, zpy) = moments(b, dx, dy);
            return finish(Local {
                ox: T::ZERO,
                oy: T::ZERO,
                area: four * t * (dx + dy) + four * a,
                cx: b / T::TWO,
                cy: h / T::TWO,
                ixx,
                iyy,
                ixy: T::ZERO,
                x_min: T::ZERO,
                x_max: b,
                y_min: T::ZERO,
                y_max: h,
                zpx: Some(zpx),
                zpy: Some(zpy),
            });
        }
        let inner_h = h - T::TWO * t;
        let r = |x, y, w, h| Rect { x, y, w, h };
        let rects = [
            r(T::ZERO, T::ZERO, b, t),
            r(T::ZERO, h - t, b, t),
            r(T::ZERO, t, t, inner_h),
            r(b - t, t, t, inner_h),
        ];
        section_of_rects(&rects).map(symmetric)
    }
}

/// Sets `ixy` to exact zero for a shape with an axis of symmetry parallel to x or y, and
/// recomputes the principal fields from it. The sum of the parts can leave a rounding residue
/// (SVERIF F4, D4.11: about `1e-32` in `f64`); the true product of inertia is 0.
pub(crate) fn symmetric<T: Float>(mut s: Section<T>) -> Section<T> {
    s.ixy = T::ZERO;
    let p = principal(Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: T::ZERO,
    });
    // With ixy = 0, i1 and i2 are ixx and iyy, so r1 and r2 are rx and ry.
    let (r1, r2) = if p.i1 == s.ixx {
        (s.rx, s.ry)
    } else {
        (s.ry, s.rx)
    };
    s.i1 = p.i1;
    s.i2 = p.i2;
    s.theta = p.theta;
    s.r1 = r1;
    s.r2 = r2;
    s
}

/// A solid ellipse given by its full axes.
///
/// Bounding box `[0, width] x [0, height]`, centre `(a, b)` with `a = width / 2` and
/// `b = height / 2`. Area `pi a b`, `ixx = pi a b^3 / 4`, `iyy = pi a^3 b / 4`,
/// `zpx = 4 a b^2 / 3`, `zpy = 4 a^2 b / 3`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ellipse<T> {
    width: T,
    height: T,
}

impl<T: Float> Ellipse<T> {
    /// An ellipse with checked full axes.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for a solid elliptical section; use [`HollowEllipse::new`] for a hole.
    /// Give finite, positive full axes `width` along x and `height` along y in
    /// one length unit. These are diameters, not semiaxes. For equal axes,
    /// [`crate::Circle::new`] expresses the same geometry with one diameter.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"width"` or `"height"`) when a dimension is NaN,
    /// infinite or not greater than 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Ellipse;
    /// let ellipse = Ellipse::new(2.0_f64, 4.0)?;
    /// assert_eq!((ellipse.width(), ellipse.height()), (2.0, 4.0));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`HollowEllipse::new`] adds a concentric hole;
    /// [`crate::Circle::new`] takes one diameter for a circle.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/hollow_box_ellipse.md#ellipsenew`.
    pub fn new(width: T, height: T) -> Result<Self, Error> {
        check_length("width", width)?;
        check_length("height", height)?;
        Ok(Self { width, height })
    }

    dims!(
        width: "The full axis along x.
# Examples
```
let shape = ricemath_sections::Ellipse::new(4.0_f64, 3.0).expect(\"valid dimensions\");
assert_eq!(shape.width(), 4.0);
```",
        height: "The full axis along y.
# Examples
```
let shape = ricemath_sections::Ellipse::new(4.0_f64, 3.0).expect(\"valid dimensions\");
assert_eq!(shape.height(), 3.0);
```",
    );
}

impl<T: Float> Shape<T> for Ellipse<T> {
    /// Area `pi a b`, `ixx = pi a b^3 / 4`, `iyy = pi a^3 b / 4`, `zpx = 4 a b^2 / 3`,
    /// `zpy = 4 a^2 b / 3`. [`Error::OutOfRange`] when a result is not finite or too small.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (w, h) = (self.width, self.height);
        let four = T::from_f64(4.0);
        let three = T::from_f64(3.0);
        let (a, b) = (w / T::TWO, h / T::TWO);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: T::PI * a * b,
            cx: a,
            cy: b,
            ixx: T::PI * a * b * b * b / four,
            iyy: T::PI * a * a * a * b / four,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: w,
            y_min: T::ZERO,
            y_max: h,
            zpx: Some(four * a * b * b / three),
            zpy: Some(four * a * a * b / three),
        })
    }
}

/// An ellipse minus a concentric inner ellipse.
///
/// Bounding box `[0, width] x [0, height]`. With `a = width / 2`, `b = height / 2`,
/// `ai = inner_width / 2`, `bi = inner_height / 2`, `da = a - ai` and `db = b - bi`:
/// area `pi (a db + bi da)`,
/// `ixx = pi/4 (a db (b^2 + b bi + bi^2) + bi^3 da)`,
/// `iyy = pi/4 (b da (a^2 + a ai + ai^2) + ai^3 db)`,
/// `zpx = 4/3 (a db (b + bi) + bi^2 da)`,
/// `zpy = 4/3 (b da (a + ai) + ai^2 db)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HollowEllipse<T> {
    width: T,
    height: T,
    inner_width: T,
    inner_height: T,
}

impl<T: Float> HollowEllipse<T> {
    /// A hollow ellipse with checked outer and inner full axes.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for concentric outer and inner ellipses; use [`Ellipse::new`] for a
    /// solid ellipse. Give all four full axes in one length unit, finite and
    /// greater than 0, with `inner_width < width` and `inner_height < height`.
    /// Pass full axes, not semiaxes or wall thicknesses. A zero inner axis
    /// is invalid; it does not select a solid ellipse.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (name `"width"`, `"height"`, `"inner_width"` or
    /// `"inner_height"`) when a dimension is NaN, infinite or not greater than 0, or when an
    /// inner axis is not less than its outer axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::HollowEllipse;
    /// let tube = HollowEllipse::new(4.0_f64, 2.0, 2.0, 1.0)?;
    /// assert_eq!((tube.inner_width(), tube.inner_height()), (2.0, 1.0));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Ellipse::new`] constructs a solid ellipse;
    /// [`crate::HollowCircle::new`] takes an outer diameter and wall thickness.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/hollow_box_ellipse.md#hollowellipsenew`.
    pub fn new(width: T, height: T, inner_width: T, inner_height: T) -> Result<Self, Error> {
        check_length("width", width)?;
        check_length("height", height)?;
        check_length("inner_width", inner_width)?;
        check_length("inner_height", inner_height)?;
        check_less("inner_width", inner_width, width)?;
        check_less("inner_height", inner_height, height)?;
        Ok(Self {
            width,
            height,
            inner_width,
            inner_height,
        })
    }

    dims!(
        width: "The outer full axis along x.
# Examples
```
let shape = ricemath_sections::HollowEllipse::new(4.0_f64, 3.0, 2.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.width(), 4.0);
```",
        height: "The outer full axis along y.
# Examples
```
let shape = ricemath_sections::HollowEllipse::new(4.0_f64, 3.0, 2.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.height(), 3.0);
```",
        inner_width: "The inner full axis along x.
# Examples
```
let shape = ricemath_sections::HollowEllipse::new(4.0_f64, 3.0, 2.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.inner_width(), 2.0);
```",
        inner_height: "The inner full axis along y.
# Examples
```
let shape = ricemath_sections::HollowEllipse::new(4.0_f64, 3.0, 2.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.inner_height(), 1.0);
```",
    );
}

impl<T: Float> Shape<T> for HollowEllipse<T> {
    /// Factored forms of the type (no difference of fourth powers). [`Error::OutOfRange`]
    /// when a result is not finite or a positive result is too small.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (w, h) = (self.width, self.height);
        let (wi, hi) = (self.inner_width, self.inner_height);
        let four = T::from_f64(4.0);
        let three = T::from_f64(3.0);
        let (a, b) = (w / T::TWO, h / T::TWO);
        let (ai, bi) = (wi / T::TWO, hi / T::TWO);
        let (da, db) = (a - ai, b - bi);
        let area = T::PI * (a * db + bi * da);
        let ixx = T::PI / four * (a * db * (b * b + b * bi + bi * bi) + bi * bi * bi * da);
        let iyy = T::PI / four * (b * da * (a * a + a * ai + ai * ai) + ai * ai * ai * db);
        let zpx = four / three * (a * db * (b + bi) + bi * bi * da);
        let zpy = four / three * (b * da * (a + ai) + ai * ai * db);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area,
            cx: a,
            cy: b,
            ixx,
            iyy,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: w,
            y_min: T::ZERO,
            y_max: h,
            zpx: Some(zpx),
            zpy: Some(zpy),
        })
    }
}
