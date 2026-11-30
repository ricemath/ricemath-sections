//! The triangle, the isosceles trapezoid and the regular polygon.
//!
//! Each shape checks its dimensions in `new` and gives the closed forms to
//! `crate::section::finish`. Source: textbook closed forms (`read: none`).

use crate::float::Float;
use crate::input::{Error, check_finite, check_length};
use crate::section::{Local, Section, Shape, finish};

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
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"base"`, then `"height"`, when the value is
    /// not finite and greater than 0, then `"apex_offset"` when it is not finite.
    /// [`Shape::section`] returns [`Error::OutOfRange`] when a result does not fit
    /// in `T`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::straight::Triangle;
    /// use ricemath_sections::Shape;
    /// let s = Triangle::new(6.0_f64, 6.0, 3.0)?.section()?;
    /// assert_eq!((s.area, s.ixx, s.zpy), (18.0, 36.0, None));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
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

    /// The base (along x, before the frame move).
    pub fn base(&self) -> T {
        self.base
    }

    /// The height (along y).
    pub fn height(&self) -> T {
        self.height
    }

    /// The x coordinate of the apex, before the frame move.
    pub fn apex_offset(&self) -> T {
        self.apex_offset
    }
}

impl<T: Float> Shape<T> for Triangle<T> {
    /// Closed forms of `spec/triangle.yaml`, in the order of `formulas.py`.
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
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"bottom_width"`, `"top_width"` or
    /// `"height"`, in that order, when the value is not finite and greater than 0.
    /// [`Shape::section`] returns [`Error::OutOfRange`] when a result does not fit
    /// in `T`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::straight::Trapezoid;
    /// use ricemath_sections::Shape;
    /// let s = Trapezoid::new(2.0_f64, 2.0, 6.0)?.section()?;
    /// assert_eq!((s.area, s.cx, s.cy), (12.0, 1.0, 3.0));
    /// assert!(s.zpx.is_some() && s.zpy.is_some());
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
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

    /// The bottom width (along x).
    pub fn bottom_width(&self) -> T {
        self.bottom_width
    }

    /// The top width (along x).
    pub fn top_width(&self) -> T {
        self.top_width
    }

    /// The height (along y).
    pub fn height(&self) -> T {
        self.height
    }
}

impl<T: Float> Shape<T> for Trapezoid<T> {
    /// Closed forms of `spec/trapezoid.yaml`, in the order of `formulas.py`.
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
/// Vertex `k` is at the angle `-pi/2 - pi/n + 2 pi k/n` from the centre
/// (`k = 0 .. n-1`). The polygon is then moved so the bounding box starts at the
/// origin. The box is the min and max of a loop over the vertices (no allocation).
/// Area `n R^2 sin(2 pi/n) / 2`,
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
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"sides"` when `sides < 3`, before the
    /// radius is checked. Name `"circumradius"` when the radius is not finite and
    /// greater than 0. [`Shape::section`] returns [`Error::OutOfRange`] when a
    /// result does not fit in `T`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::straight::RegularPolygon;
    /// use ricemath_sections::Shape;
    /// let s = RegularPolygon::new(4, 1.0_f64)?.section()?;
    /// assert!((s.area - 2.0).abs() < 1e-12);
    /// assert_eq!((s.ixx, s.zpx), (s.iyy, None));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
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

    /// The number of sides (at least 3).
    pub fn sides(&self) -> u32 {
        self.sides
    }

    /// The circumradius.
    pub fn circumradius(&self) -> T {
        self.circumradius
    }
}

impl<T: Float> Shape<T> for RegularPolygon<T> {
    /// Closed forms of `spec/regular_polygon.yaml`, in the order of `formulas.py`.
    fn section(&self) -> Result<Section<T>, Error> {
        let r = self.circumradius;
        let nn = T::from_u32(self.sides);
        let two = T::TWO;
        let mut x_min = T::ZERO;
        let mut x_max = T::ZERO;
        let mut y_min = T::ZERO;
        let mut y_max = T::ZERO;
        for k in 0..self.sides {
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
        let turn = two * T::PI / nn;
        let s2 = turn.sin();
        let i = nn * r * r * r * r * s2 * (two + turn.cos()) / T::from_u32(24);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area: nn * r * r * s2 / two,
            cx: -x_min,
            cy: -y_min,
            ixx: i,
            iyy: i,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max: x_max - x_min,
            y_min: T::ZERO,
            y_max: y_max - y_min,
            zpx: None,
            zpy: None,
        })
    }
}
