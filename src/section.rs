//! The result types of every shape, and the shared step that fills the derived fields.
//!
//! Design points S2 and S3 (`PLAN.md`). A shape row computes the area, the centroid, the
//! centroidal second moments, the bounding box and the plastic moduli, and gives them to the
//! crate-internal [`finish`], which fills every other field and applies the range rule.

use crate::float::Float;
use crate::input::{Error, finite, positive};
use crate::transform::{Moments, principal};

/// The geometric properties of a plane section. Design point S2 of `PLAN.md`.
///
/// All lengths are in the one length unit of the inputs: the area in unit^2, the first
/// moments in unit^3 (the moduli), the second moments in unit^4, the angle in radians. The
/// second moments are about axes through the centroid, parallel to the x and y axes of the
/// frame of the input. A standard shape is placed so that the lower-left corner of its
/// bounding box is the origin (design point S3).
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Rectangle, Section, Shape};
/// let s: Section<f64> = Rectangle::new(2.0_f64, 3.0)?.section()?;
/// assert_eq!(s.area, 6.0);
/// assert_eq!((s.cx, s.cy), (1.0, 1.5));
/// assert!((s.ixx - 4.5).abs() < 1e-15);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Section<T> {
    /// The area.
    pub area: T,
    /// The x coordinate of the centroid, in the frame of the input.
    pub cx: T,
    /// The y coordinate of the centroid, in the frame of the input.
    pub cy: T,
    /// The second moment of area about the centroidal axis parallel to x: the integral of
    /// `(y - cy)^2`.
    pub ixx: T,
    /// The second moment of area about the centroidal axis parallel to y: the integral of
    /// `(x - cx)^2`.
    pub iyy: T,
    /// The product of inertia about the centroidal axes: the integral of
    /// `(x - cx) (y - cy)`.
    pub ixy: T,
    /// The polar second moment about the centroid, `ixx + iyy` (not the torsion constant).
    pub polar: T,
    /// The larger principal second moment.
    pub i1: T,
    /// The smaller principal second moment (`i2 <= i1`; 0 when the computed value is not
    /// greater than 0).
    pub i2: T,
    /// The angle from the x axis to the axis of `i1`, counterclockwise, in radians, in
    /// `(-pi/2, pi/2]`. It is 0 when `ixy = 0` and `ixx >= iyy` (also when `i1 = i2`), and
    /// `pi/2` when `ixy = 0` and `ixx < iyy`. When `i1` and `i2` are nearly equal, the angle
    /// is ill-conditioned.
    pub theta: T,
    /// The radius of gyration about the centroidal x axis, `sqrt(ixx / area)`.
    pub rx: T,
    /// The radius of gyration about the centroidal y axis, `sqrt(iyy / area)`.
    pub ry: T,
    /// The radius of gyration about the axis of `i1`.
    pub r1: T,
    /// The radius of gyration about the axis of `i2` (the smallest radius of gyration).
    pub r2: T,
    /// The distance from the centroid to the left edge of the bounding box.
    pub c_left: T,
    /// The distance from the centroid to the right edge of the bounding box.
    pub c_right: T,
    /// The distance from the centroid to the bottom edge of the bounding box.
    pub c_bottom: T,
    /// The distance from the centroid to the top edge of the bounding box.
    pub c_top: T,
    /// The elastic section modulus for the bottom fibre, `ixx / c_bottom`.
    pub zx_bottom: T,
    /// The elastic section modulus for the top fibre, `ixx / c_top`.
    pub zx_top: T,
    /// The elastic section modulus for the left fibre, `iyy / c_left`.
    pub zy_left: T,
    /// The elastic section modulus for the right fibre, `iyy / c_right`.
    pub zy_right: T,
    /// The plastic section modulus for bending about the horizontal equal-area axis, where the
    /// shape has a closed form for it in this crate; else `None`.
    pub zpx: Option<T>,
    /// The plastic section modulus for bending about the vertical equal-area axis, where the
    /// shape has a closed form for it in this crate; else `None`.
    pub zpy: Option<T>,
}

/// The plastic properties of a polygon: the moduli and the plastic neutral axes (the
/// equal-area lines), the result of `polygon_plastic`. Design point S9 of `PLAN.md`.
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Plastic, polygon_plastic};
/// let square = [[0.0_f64, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
/// let p: Plastic<f64> = polygon_plastic(&square)?;
/// assert!((p.y_pna - 1.0).abs() < 1e-15);
/// assert!((p.zpx - 2.0).abs() < 1e-15);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Plastic<T> {
    /// The plastic modulus about the horizontal equal-area line `y = y_pna`.
    pub zpx: T,
    /// The plastic modulus about the vertical equal-area line `x = x_pna`.
    pub zpy: T,
    /// The x coordinate of the vertical equal-area line.
    pub x_pna: T,
    /// The y coordinate of the horizontal equal-area line.
    pub y_pna: T,
}

/// A shape with checked dimensions that gives its section properties.
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Circle, Rectangle, Shape};
/// fn area<S: Shape<f64>>(shape: &S) -> Result<f64, ricemath_sections::Error> {
///     Ok(shape.section()?.area)
/// }
/// assert_eq!(area(&Rectangle::new(2.0, 3.0)?)?, 6.0);
/// assert!((area(&Circle::new(2.0)?)? - core::f64::consts::PI).abs() < 1e-15);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
pub trait Shape<T: Float> {
    /// The section properties of the shape.
    ///
    /// Precision (owner decision D45): a standard shape computes its closed form in the
    /// caller's type `T`, not in f64, and each f64 coefficient rounds once to `T`;
    /// [`CircularSegment`](crate::CircularSegment) uses strips in the caller's type `T`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] when a result is not finite or a positive result is below the
    /// smallest normal value of `T` (very large or very small dimensions).
    fn section(&self) -> Result<Section<T>, Error>;
}

/// The values that a shape gives to [`finish`]. The centroid and the bounding box are
/// relative to the local origin `(ox, oy)`, so that a section far from the origin keeps its
/// accuracy (design point S5).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Local<T> {
    /// The local origin, in the frame of the input.
    pub ox: T,
    pub oy: T,
    /// The area.
    pub area: T,
    /// The centroid, relative to the local origin.
    pub cx: T,
    pub cy: T,
    /// The centroidal second moments.
    pub ixx: T,
    pub iyy: T,
    pub ixy: T,
    /// The bounding box, relative to the local origin.
    pub x_min: T,
    pub x_max: T,
    pub y_min: T,
    pub y_max: T,
    /// The plastic moduli, where the shape has a closed form.
    pub zpx: Option<T>,
    pub zpy: Option<T>,
}

/// Fills every field of [`Section`] from `l` and applies the range rule: a result that is
/// not finite, or a positive result below the smallest normal value of `T`, gives
/// [`Error::OutOfRange`]. `i2` and `r2` are not range-checked (they may be 0).
pub(crate) fn finish<T: Float>(l: Local<T>) -> Result<Section<T>, Error> {
    let area = positive("area", l.area)?;
    let ixx = positive("ixx", l.ixx)?;
    let iyy = positive("iyy", l.iyy)?;
    let ixy = finite("ixy", l.ixy)?;
    let polar = positive("polar", ixx + iyy)?;
    let p = principal(Moments { ixx, iyy, ixy });
    let i1 = positive("i1", p.i1)?;
    let i2 = if p.i2 > T::ZERO { p.i2 } else { T::ZERO };
    let c_left = positive("c_left", l.cx - l.x_min)?;
    let c_right = positive("c_right", l.x_max - l.cx)?;
    let c_bottom = positive("c_bottom", l.cy - l.y_min)?;
    let c_top = positive("c_top", l.y_max - l.cy)?;
    let zpx = l.zpx.map(|z| positive("zpx", z)).transpose()?;
    let zpy = l.zpy.map(|z| positive("zpy", z)).transpose()?;
    Ok(Section {
        area,
        cx: finite("cx", l.ox + l.cx)?,
        cy: finite("cy", l.oy + l.cy)?,
        ixx,
        iyy,
        ixy,
        polar,
        i1,
        i2,
        theta: p.theta,
        rx: positive("rx", (ixx / area).sqrt())?,
        ry: positive("ry", (iyy / area).sqrt())?,
        r1: positive("r1", (i1 / area).sqrt())?,
        r2: (i2 / area).sqrt(),
        c_left,
        c_right,
        c_bottom,
        c_top,
        zx_bottom: positive("zx_bottom", ixx / c_bottom)?,
        zx_top: positive("zx_top", ixx / c_top)?,
        zy_left: positive("zy_left", iyy / c_left)?,
        zy_right: positive("zy_right", iyy / c_right)?,
        zpx,
        zpy,
    })
}

#[cfg(test)]
mod tests {
    use super::{Local, finish};
    use crate::input::Error;

    fn unit_square(ox: f64) -> Local<f64> {
        Local {
            ox,
            oy: 0.0,
            area: 1.0,
            cx: 0.5,
            cy: 0.5,
            ixx: 1.0 / 12.0,
            iyy: 1.0 / 12.0,
            ixy: 0.0,
            x_min: 0.0,
            x_max: 1.0,
            y_min: 0.0,
            y_max: 1.0,
            zpx: Some(0.25),
            zpy: None,
        }
    }

    #[test]
    fn fills_the_derived_fields() {
        let s = finish(unit_square(1e6)).unwrap();
        assert_eq!(s.cx, 1e6 + 0.5);
        assert_eq!(s.c_left, 0.5);
        assert_eq!(s.polar, 1.0 / 6.0);
        assert_eq!(s.i1, s.i2);
        assert_eq!(s.theta, 0.0);
        assert_eq!(s.zx_top, 1.0 / 6.0);
        assert_eq!(s.zpx, Some(0.25));
        assert_eq!(s.zpy, None);
    }

    #[test]
    fn range_rule() {
        let mut l = unit_square(0.0);
        l.ixx = f64::INFINITY;
        assert_eq!(finish(l), Err(Error::OutOfRange { name: "ixx" }));
        let mut l = unit_square(0.0);
        l.area = f64::MIN_POSITIVE / 4.0;
        assert_eq!(finish(l), Err(Error::OutOfRange { name: "area" }));
        let mut l = unit_square(0.0);
        l.zpx = Some(f64::NAN);
        assert_eq!(finish(l), Err(Error::OutOfRange { name: "zpx" }));
    }
}
