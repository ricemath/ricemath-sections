//! The triangle, the isosceles trapezoid and the regular polygon.
//!
//! Each shape checks its dimensions in `new` and gives the closed forms to
//! `crate::section::finish`. Source: textbook closed forms of mechanics of
//! materials (`read: none`); the fixtures check them against mpmath (route O)
//! and against polygon sums of the outline (route S).

use crate::float::Float;
use crate::input::{Error, check_finite, check_length};
use crate::section::{Local, Section, Shape, finish};

/// A triangle with a horizontal base and an apex at a given offset.
///
/// Vertices `(0, 0)`, `(base, 0)` and `(apex_offset, height)`, then moved in x
/// by `-min(0, apex_offset)` so the bounding box starts at the origin.
/// `apex_offset` may be negative or greater than `base`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle<T> {
    base: T,
    height: T,
    apex_offset: T,
}

impl<T: Float> Triangle<T> {
    /// A triangle with checked dimensions.
    ///
    /// Area `b h / 2`, `cy = h / 3`, `ixx = b h^3 / 36`,
    /// `iyy = b h (b^2 - a b + a^2) / 36`, `ixy = b h^2 (2 a - b) / 72`,
    /// `zpx = b h^2 (2 - sqrt(2)) / 6`. `zpy` is `None` (no closed form).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `base` or `height` is NaN, infinite or not
    /// greater than 0 (names `"base"` and `"height"`), or when `apex_offset` is
    /// not finite (name `"apex_offset"`). [`Error::OutOfRange`] from [`Shape::section`]
    /// when a result does not fit in `T`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::straight::Triangle;
    /// use ricemath_sections::Shape;
    /// let s = Triangle::new(6.0_f64, 6.0, 3.0)?.section()?;
    /// assert_eq!(s.area, 18.0);
    /// assert_eq!(s.ixx, 36.0);
    /// assert_eq!(s.zpy, None);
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
    /// The closed forms of `spec/triangle.yaml`, in the operation order of
    /// `triangle` in `tools/oracle/formulas.py`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (b, h, a) = (self.base, self.height, self.apex_offset);
        let two = T::TWO;
        let three = T::from_u32(3);
        let six = T::from_u32(6);
        let thirty_six = T::from_u32(36);
        let seventy_two = T::from_u32(72);
        // The bounding box starts at x = 0. `x0` is the unmoved left edge.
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
/// Vertices `(0, 0)`, `(bottom_width, 0)`, `((bottom_width + top_width) / 2, height)`
/// and `((bottom_width - top_width) / 2, height)`, then moved in x by
/// `-min(0, (bottom_width - top_width) / 2)` so the bounding box starts at the origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trapezoid<T> {
    bottom_width: T,
    top_width: T,
    height: T,
}

impl<T: Float> Trapezoid<T> {
    /// A trapezoid with checked dimensions.
    ///
    /// With `s = b1 + b2`: area `h s / 2`, `cy = h (b1 + 2 b2) / (3 s)`,
    /// `ixx = h^3 ((b1^2 + 4 b1 b2 + b2^2) / (36 s))` (this order, so `h^3 b^2`
    /// does not overflow), `iyy = h s (b1^2 + b2^2) / 48`,
    /// `zpy = h (b1^2 + b1 b2 + b2^2) / 12`. `zpx` uses the equal-area line
    /// `yp = h s / (2 (m + b1))`, `m = sqrt((b1^2 + b2^2) / 2)`,
    /// `k = (b2 - b1) / h` and `G(y) = b1 (y^2 / 2 - yp y) + k (y^3 / 3 - yp y^2 / 2)`,
    /// `zpx = G(h) - 2 G(yp)`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when `bottom_width`, `top_width` or `height` is
    /// NaN, infinite or not greater than 0, named in that order.
    /// [`Error::OutOfRange`] from [`Shape::section`] when a result does not fit in `T`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::straight::Trapezoid;
    /// use ricemath_sections::Shape;
    /// let s = Trapezoid::new(2.0_f64, 2.0, 6.0)?.section()?;
    /// assert_eq!(s.area, 12.0);
    /// assert_eq!((s.cx, s.cy), (1.0, 3.0));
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
    /// The closed forms of `spec/trapezoid.yaml`, in the operation order of
    /// `trapezoid` in `tools/oracle/formulas.py`.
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
        let area = h * s / two;
        let cy = h * (b1 + two * b2) / (three * s);
        // Divide by `36 s` before multiplying by `h^3` (no `h^3 b^2` product).
        let ixx = h * h * h * ((b1 * b1 + four * b1 * b2 + b2 * b2) / (thirty_six * s));
        let iyy = h * s * (b1 * b1 + b2 * b2) / forty_eight;
        let zpy = h * (b1 * b1 + b1 * b2 + b2 * b2) / twelve;
        let m = ((b1 * b1 + b2 * b2) / two).sqrt();
        let yp = h * s / (two * (m + b1));
        let k = (b2 - b1) / h;
        let g = |y: T| b1 * (y * y / two - yp * y) + k * (y * y * y / three - yp * y * y / two);
        let zpx = g(h) - two * g(yp);
        finish(Local {
            ox: T::ZERO,
            oy: T::ZERO,
            area,
            cx: b1 / two - x0,
            cy,
            ixx,
            iyy,
            ixy: T::ZERO,
            x_min: T::ZERO,
            x_max,
            y_min: T::ZERO,
            y_max: h,
            zpx: Some(zpx),
            zpy: Some(zpy),
        })
    }
}

/// A regular polygon with a horizontal bottom edge, given by its number of sides
/// and its circumradius.
///
/// Vertex `k` lies at the angle `-pi/2 - pi/n + 2 pi k/n` from the centre
/// (`k = 0 .. n-1`). The polygon is then moved so the bounding box starts at the
/// origin. The box is the min and max of the vertices (a loop, no allocation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegularPolygon<T> {
    sides: u32,
    circumradius: T,
}

impl<T: Float> RegularPolygon<T> {
    /// A regular polygon with checked dimensions.
    ///
    /// Area `n R^2 sin(2 pi/n) / 2`,
    /// `ixx = iyy = n R^4 sin(2 pi/n) (2 + cos(2 pi/n)) / 24`, `ixy = 0`.
    /// `zpx` and `zpy` are `None` (no closed form).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with name `"sides"` when `sides < 3`, checked
    /// before the radius. Name `"circumradius"` when the radius is NaN, infinite
    /// or not greater than 0. [`Error::OutOfRange`] from [`Shape::section`] when
    /// a result does not fit in `T`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::straight::RegularPolygon;
    /// use ricemath_sections::Shape;
    /// let s = RegularPolygon::new(4, 1.0_f64)?.section()?;
    /// assert!((s.area - 2.0).abs() < 1e-12);
    /// assert_eq!(s.ixx, s.iyy);
    /// assert_eq!(s.zpx, None);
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
    /// The closed forms of `spec/regular_polygon.yaml`, in the operation order of
    /// `regular_polygon` in `tools/oracle/formulas.py`. The bounding box is a loop
    /// over the vertices.
    fn section(&self) -> Result<Section<T>, Error> {
        let r = self.circumradius;
        let nn = T::from_u32(self.sides);
        let two = T::TWO;
        let twenty_four = T::from_u32(24);
        let mut x_min = T::ZERO;
        let mut x_max = T::ZERO;
        let mut y_min = T::ZERO;
        let mut y_max = T::ZERO;
        for k in 0..self.sides {
            let phi = (-T::PI / two) - (T::PI / nn) + (two * T::PI * T::from_u32(k) / nn);
            let x = r * phi.cos();
            let y = r * phi.sin();
            if k == 0 {
                x_min = x;
                x_max = x;
                y_min = y;
                y_max = y;
            } else {
                if x < x_min {
                    x_min = x;
                }
                if x > x_max {
                    x_max = x;
                }
                if y < y_min {
                    y_min = y;
                }
                if y > y_max {
                    y_max = y;
                }
            }
        }
        let turn = two * T::PI / nn;
        let s2 = turn.sin();
        let i = nn * r * r * r * r * s2 * (two + turn.cos()) / twenty_four;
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
