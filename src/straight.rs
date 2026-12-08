//! The triangle, the isosceles trapezoid and the regular polygon.
//!
//! Each shape checks its dimensions in `new` and gives the closed forms to
//! `crate::section::finish`. Source: textbook closed forms (`read: none`).

use crate::float::Float;
use crate::input::{Error, check_finite, check_length};
use crate::section::{Local, Section, Shape, finish};

// One reader per input dimension: `pub fn <name>(&self)`, as the stub requires.
macro_rules! dim {
    ($name:ident: $ty:ty, $doc:literal) => {
        #[doc = $doc]
        /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
        ///
        /// # Usage
        /// Read the stored input. Lengths retain the constructor's length unit.
        /// # See also
        /// [`Self::new`], [`Shape::section`].
        pub fn $name(&self) -> $ty {
            self.$name
        }
    };
}

/// A triangle with a horizontal base and an apex at `(apex_offset, height)`.
///
/// Frame: vertices `(0, 0)`, `(base, 0)`, `(apex_offset, height)`, moved in x by
/// `-min(0, apex_offset)` so the bounding box starts at the origin. `apex_offset`
/// may be negative or greater than `base`. Area `b h / 2`, `cy = h / 3`,
/// `ixx = b h^3 / 36`, `iyy = b h (b^2 - a b + a^2) / 36`,
/// `ixy = b h^2 (2 a - b) / 72`, `zpx = b h^2 (2 - sqrt(2)) / 6`, `zpy` is `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle<T> {
    base: T,
    height: T,
    apex_offset: T,
}

impl<T: Float> Triangle<T> {
    /// A triangle with checked dimensions.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for a triangle with a horizontal base; use [`Trapezoid::new`] for two
    /// parallel sides. `base` and `height` must be finite and greater than zero.
    /// Give both and the finite `apex_offset` in one length unit.
    /// The offset is measured from the left base vertex, not from the centroid;
    /// it may be negative or greater than `base`. Call [`Shape::section`] for properties.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"base"`, then `"height"`, when the value is
    /// not finite and greater than 0, then `"apex_offset"` when it is not finite.
    /// [`Shape::section`] returns [`Error::OutOfRange`] when a result does not fit in `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Triangle;
    /// use ricemath_sections::Shape;
    /// let s = Triangle::new(6.0_f64, 6.0, 3.0)?.section()?;
    /// assert_eq!((s.area, s.ixx, s.zpy), (18.0, 36.0, None));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Trapezoid::new`] constructs an isosceles trapezoid;
    /// [`crate::polygon()`] accepts arbitrary vertices.
    pub fn new(base: T, height: T, apex_offset: T) -> Result<Self, Error> {
        check_length("base", base)?;
        check_length("height", height)?;
        check_finite("apex_offset", apex_offset)?;
        Ok(Self {
            base,
            height,
            apex_offset,
        })
    }

    dim!(base: T, "The base (along x, before the frame move).
# Examples
```
let shape = ricemath_sections::Triangle::new(4.0_f64, 3.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.base(), 4.0);
```");
    dim!(height: T, "The height (along y).
# Examples
```
let shape = ricemath_sections::Triangle::new(4.0_f64, 3.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.height(), 3.0);
```");
    dim!(apex_offset: T, "The x coordinate of the apex, before the frame move.
# Examples
```
let shape = ricemath_sections::Triangle::new(4.0_f64, 3.0, 1.0).expect(\"valid dimensions\");
assert_eq!(shape.apex_offset(), 1.0);
```");
}

impl<T: Float> Shape<T> for Triangle<T> {
    /// Closed forms of `spec/triangle.yaml`, in the order of `formulas.py`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (b, h, a) = (self.base, self.height, self.apex_offset);
        let two = T::TWO;
        let three = T::from_u32(3);
        let six = T::from_u32(6);
        let thirty_six = T::from_u32(36);
        let seventy_two = T::from_u32(72);
        // `x0` is the unmoved left edge; the box then starts at x = 0.
        let x0 = if a < T::ZERO { a } else { T::ZERO };
        let x_max = (if b > a { b } else { a }) - x0;
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: b * h / two,
            cx: (b + a) / three - x0,
            cy: h / three,
            ixx: b * h * h * h / thirty_six,
            iyy: b * h * (b * b - a * b + a * a) / thirty_six,
            ixy: b * h * h * (two * a - b) / seventy_two,
            x_min: T::ZERO,
            x_max,
            y_min: T::ZERO,
            y_max: h,
            zpx: Some(b * h * h * (two - two.sqrt()) / six),
            zpy: None,
        })
    }
}

/// An isosceles trapezoid with horizontal parallel sides.
///
/// Frame: `(0, 0)`, `(b1, 0)`, `((b1 + b2) / 2, h)`, `((b1 - b2) / 2, h)`, moved
/// in x by `-min(0, (b1 - b2) / 2)`. With `s = b1 + b2`: area `h s / 2`,
/// `cy = h (b1 + 2 b2) / (3 s)`, `ixx = h^3 ((b1^2 + 4 b1 b2 + b2^2) / (36 s))`
/// (that order, so `h^3 b^2` does not overflow), `iyy = h s (b1^2 + b2^2) / 48`,
/// `zpy = h (b1^2 + b1 b2 + b2^2) / 12`. `zpx = G(h) - 2 G(yp)` with
/// `m = sqrt((b1^2 + b2^2) / 2)`, `yp = h s / (2 (m + b1))`, `k = (b2 - b1) / h`
/// and `G(y) = b1 (y^2 / 2 - yp y) + k (y^3 / 3 - yp y^2 / 2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trapezoid<T> {
    bottom_width: T,
    top_width: T,
    height: T,
}

impl<T: Float> Trapezoid<T> {
    /// A trapezoid with checked dimensions.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for an isosceles trapezoid; use [`Triangle::new`] for a pointed apex.
    /// `bottom_width`, `top_width` and `height` must be finite and greater than
    /// zero, in one length unit. Either width may be larger; equal widths give
    /// a rectangle. A zero top width is rejected. Call [`Shape::section`] for properties.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"bottom_width"`, `"top_width"` or `"height"`,
    /// in that order, when the value is not finite and greater than 0.
    /// [`Shape::section`] returns [`Error::OutOfRange`] when a result does not fit in `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Trapezoid;
    /// use ricemath_sections::Shape;
    /// let s = Trapezoid::new(2.0_f64, 2.0, 6.0)?.section()?;
    /// assert_eq!((s.area, s.cx, s.cy), (12.0, 1.0, 3.0));
    /// assert!(s.zpx.is_some() && s.zpy.is_some());
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Triangle::new`] constructs a pointed triangle;
    /// [`crate::Rectangle::new`] constructs the equal-width case directly.
    pub fn new(bottom_width: T, top_width: T, height: T) -> Result<Self, Error> {
        check_length("bottom_width", bottom_width)?;
        check_length("top_width", top_width)?;
        check_length("height", height)?;
        Ok(Self {
            bottom_width,
            top_width,
            height,
        })
    }

    dim!(bottom_width: T, "The bottom width (along x).
# Examples
```
let shape = ricemath_sections::Trapezoid::new(4.0_f64, 2.0, 3.0).expect(\"valid dimensions\");
assert_eq!(shape.bottom_width(), 4.0);
```");
    dim!(top_width: T, "The top width (along x).
# Examples
```
let shape = ricemath_sections::Trapezoid::new(4.0_f64, 2.0, 3.0).expect(\"valid dimensions\");
assert_eq!(shape.top_width(), 2.0);
```");
    dim!(height: T, "The height (along y).
# Examples
```
let shape = ricemath_sections::Trapezoid::new(4.0_f64, 2.0, 3.0).expect(\"valid dimensions\");
assert_eq!(shape.height(), 3.0);
```");
}

impl<T: Float> Shape<T> for Trapezoid<T> {
    /// Closed forms of `spec/trapezoid.yaml`, in the order of `formulas.py`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (b1, b2, h) = (self.bottom_width, self.top_width, self.height);
        let two = T::TWO;
        let three = T::from_u32(3);
        let four = T::from_u32(4);
        let twelve = T::from_u32(12);
        let thirty_six = T::from_u32(36);
        let forty_eight = T::from_u32(48);
        let x0 = if b2 > b1 { (b1 - b2) / two } else { T::ZERO };
        let x_max = (if b1 > b2 { b1 } else { (b1 + b2) / two }) - x0;
        let s = b1 + b2;
        let m = ((b1 * b1 + b2 * b2) / two).sqrt();
        let yp = h * s / (two * (m + b1));
        let k = (b2 - b1) / h;
        // `G` as written in the spec: `b1 (y^2/2 - yp y) + k (y^3/3 - yp y^2/2)`.
        let g = |y: T| b1 * (y * y / two - yp * y) + k * (y * y * y / three - yp * y * y / two);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: h * s / two,
            cx: b1 / two - x0,
            cy: h * (b1 + two * b2) / (three * s),
            ixx: h * h * h * ((b1 * b1 + four * b1 * b2 + b2 * b2) / (thirty_six * s)),
            iyy: h * s * (b1 * b1 + b2 * b2) / forty_eight,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max,
            y_min: T::ZERO,
            y_max: h,
            zpx: Some(g(h) - two * g(yp)),
            zpy: Some(h * (b1 * b1 + b1 * b2 + b2 * b2) / twelve),
        })
    }
}

/// A regular polygon with a horizontal bottom edge.
///
/// Vertex `k` is at `-pi/2 - pi/n + 2 pi k/n` (`k = 0 .. n-1`). The bounding box,
/// the min and max of a loop over the vertices (no allocation; closed forms above
/// 4096 sides), then starts at the origin. Area `n R^2 sin(2 pi/n) / 2`,
/// `ixx = iyy = n R^4 sin(2 pi/n) (2 + cos(2 pi/n)) / 24`, `ixy = 0`.
/// `zpx` and `zpy` are `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegularPolygon<T> {
    sides: u32,
    circumradius: T,
}

impl<T: Float> RegularPolygon<T> {
    /// A regular polygon with checked dimensions.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for equal sides and angles; use [`crate::polygon()`] for caller vertices.
    /// `sides` is a dimensionless `u32` of at least 3, with no further limit.
    /// `circumradius` is a finite, positive length from the centre to a vertex,
    /// not to an edge. Call [`Shape::section`] for properties; it visits every vertex
    /// up to 4096 sides and uses closed forms above, so its time stays bounded.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"sides"` when `sides < 3`, before the radius
    /// is checked, and `"circumradius"` when the radius is not finite and greater
    /// than 0. [`Shape::section`] returns [`Error::OutOfRange`] when a result does
    /// not fit in `T`.
    /// Every `u32` side count of at least 3, including `u32::MAX`, is accepted by this constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::RegularPolygon;
    /// use ricemath_sections::Shape;
    /// let s = RegularPolygon::new(4, 1.0_f64)?.section()?;
    /// assert!((s.area - 2.0).abs() < 1e-12);
    /// assert_eq!((s.ixx, s.zpx), (s.iyy, None));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::polygon()`] accepts arbitrary vertices;
    /// [`crate::polygon_plastic`] also computes polygon plastic moduli.
    pub fn new(sides: u32, circumradius: T) -> Result<Self, Error> {
        if sides < 3 {
            return Err(Error::InvalidInput {
                name: "sides",
                reason: "must be at least 3",
            });
        }
        check_length("circumradius", circumradius)?;
        Ok(Self {
            sides,
            circumradius,
        })
    }

    dim!(sides: u32, "The number of sides (at least 3).
# Examples
```
let shape = ricemath_sections::RegularPolygon::new(6, 2.0_f64).expect(\"valid dimensions\");
assert_eq!(shape.sides(), 6);
```");
    dim!(circumradius: T, "The circumradius.
# Examples
```
let shape = ricemath_sections::RegularPolygon::new(6, 2.0_f64).expect(\"valid dimensions\");
assert_eq!(shape.circumradius(), 2.0);
```");
}

impl<T: Float> Shape<T> for RegularPolygon<T> {
    /// Closed forms of `spec/regular_polygon.yaml`, in the order of `formulas.py`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        let r = self.circumradius;
        let nn = T::from_u32(self.sides);
        let two = T::TWO;
        let (cx, cy, x_max, y_max) = if self.sides <= LOOP_SIDES {
            vertex_box(self.sides, r)
        } else {
            closed_box(self.sides, r)
        };
        let turn = two * T::PI / nn;
        let s2 = turn.sin();
        let i = nn * r * r * r * r * s2 * (two + turn.cos()) / T::from_u32(24);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: nn * r * r * s2 / two,
            cx,
            cy,
            ixx: i,
            iyy: i,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max,
            y_min: T::ZERO,
            y_max,
            zpx: None,
            zpy: None,
        })
    }
}

/// Side counts up to this limit take the bounding box from a loop over the
/// vertices; larger counts use the closed forms of [`closed_box`], so the time of
/// [`RegularPolygon`]'s `section` stays bounded for every `u32` side count.
const LOOP_SIDES: u32 = 4096;

/// Bounding box `(cx, cy, width, height)` from the min and max of a loop over the
/// vertices `phi_k = -pi/2 - pi/n + 2 pi k/n` (no allocation).
fn vertex_box<T: Float>(sides: u32, r: T) -> (T, T, T, T) {
    let nn = T::from_u32(sides);
    let two = T::TWO;
    let mut x_min = T::ZERO;
    let mut x_max = T::ZERO;
    let mut y_min = T::ZERO;
    let mut y_max = T::ZERO;
    for k in 0..sides {
        let phi = (-T::PI / two) - (T::PI / nn) + (two * T::PI * T::from_u32(k) / nn);
        let (x, y) = (r * phi.cos(), r * phi.sin());
        if k == 0 {
            (x_min, x_max, y_min, y_max) = (x, x, y, y);
        } else {
            x_min = if x < x_min { x } else { x_min };
            x_max = if x > x_max { x } else { x_max };
            y_min = if y < y_min { y } else { y_min };
            y_max = if y > y_max { y } else { y_max };
        }
    }
    (-x_min, -y_min, x_max - x_min, y_max - y_min)
}

/// Bounding box `(cx, cy, width, height)` from closed forms, with no loop over the
/// vertices. The bottom edge (`k = 0, 1`) is at `y = -R cos(pi/n)`. The top is a
/// vertex (`y = R`) for odd `n` and an edge (`y = R cos(pi/n)`) for even `n`. The
/// shape is symmetric about `x = 0`; the vertex closest to `phi = 0` has
/// `|phi| = pi m/(2n)` with `q = (n + 2) mod 4` and `m = min(q, 4 - q)`, so the
/// half width is `R cos(pi m/(2n))`.
fn closed_box<T: Float>(sides: u32, r: T) -> (T, T, T, T) {
    let half_turn = T::PI / T::from_u32(sides);
    let apothem = r * half_turn.cos();
    let top = if sides % 2 == 1 { r } else { apothem };
    let q = (sides % 4 + 2) % 4;
    let x_half = match q.min(4 - q) {
        0 => r,
        1 => r * (half_turn / T::TWO).cos(),
        _ => apothem,
    };
    (x_half, apothem, x_half + x_half, apothem + top)
}
