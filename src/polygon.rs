//! Section properties of a simple polygon by Green's theorem, without allocation.
//!
//! Sums use the first vertex as a local origin to preserve accuracy far from the frame
//! origin. The returned centroid is in the caller's frame; moments are centroidal.

use crate::float::Float;
use crate::input::{Error, check_finite};
use crate::section::{Local, Section, finish};

/// Computes the section properties of a simple polygon in the caller's coordinate frame.
///
/// Vertices follow the boundary in either order; the closing edge is implicit.
/// Self-intersection is not checked. Plastic moduli are `None`.
///
/// With coordinates relative to the first vertex, each edge contributes cross product
/// `cr = x0*y1 - x1*y0`. Area is `sum(cr)/2`; first moments are
/// `sum(cr*(x0+x1))/6` and the same in y. Second moments use
/// `sum(cr*(y0*y0+y0*y1+y1*y1))/12` and the same in x; the product uses
/// `sum(cr*(x0*y1+2*x0*y0+2*x1*y1+x1*y0))/24`. Signed sums are made positive
/// for clockwise input, then the parallel-axis rule gives centroidal moments.
///
/// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
///
/// # Usage
///
/// Use for area, centroid, and centroidal moments of a simple polygon; use
/// [`crate::polygon_plastic`] for plastic moduli, which are `None` here. Give
/// at least three finite `[x, y]` vertices in one length unit, ordered along
/// the boundary, with nonzero area; either winding is accepted and closure
/// is implicit. Area is in length squared and moments in length to the fourth.
/// Self-intersections are not checked; unordered points are not a boundary.
///
/// # Errors
///
/// Checks, in order: [`Error::TooFewVertices`] for fewer than three vertices,
/// [`Error::InvalidInput`] (name `"vertices"`) for a nonfinite coordinate, and
/// [`Error::ZeroArea`] for zero computed area. [`Error::OutOfRange`] indicates a
/// nonfinite result or a positive result below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_sections::polygon;
/// let section = polygon(&[[0.0_f64, 0.0], [3.0, 0.0], [3.0, 2.0], [0.0, 2.0]])?;
/// assert_eq!(section.area, 6.0);
/// assert_eq!((section.cx, section.cy), (1.5, 1.0));
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`crate::polygon_plastic`] computes plastic moduli and equal-area axes;
/// [`crate::Rectangle::new`] provides a checked rectangular shape.
///
/// # References
///
/// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/polygon.md#polygon`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
pub fn polygon<T: Float>(vertices: &[[T; 2]]) -> Result<Section<T>, Error> {
    if vertices.len() < 3 {
        return Err(Error::TooFewVertices {
            count: vertices.len(),
        });
    }
    for &[x, y] in vertices {
        check_finite("vertices", x)?;
        check_finite("vertices", y)?;
    }
    let &[ox, oy] = vertices.first().ok_or(Error::TooFewVertices {
        count: vertices.len(),
    })?;
    let (mut a, mut sx, mut sy) = (T::ZERO, T::ZERO, T::ZERO);
    let (mut sxx, mut syy, mut sxy) = (T::ZERO, T::ZERO, T::ZERO);
    let (mut x_min, mut x_max) = (T::ZERO, T::ZERO);
    let (mut y_min, mut y_max) = (T::ZERO, T::ZERO);
    let next = vertices.iter().cycle().skip(1);
    for (&[x, y], &[next_x, next_y]) in vertices.iter().zip(next) {
        let (x0, y0) = (x - ox, y - oy);
        let (x1, y1) = (next_x - ox, next_y - oy);
        let cr = x0 * y1 - x1 * y0;
        a += cr;
        sx += cr * (x0 + x1);
        sy += cr * (y0 + y1);
        sxx += cr * (y0 * y0 + y0 * y1 + y1 * y1);
        syy += cr * (x0 * x0 + x0 * x1 + x1 * x1);
        sxy += cr * (x0 * y1 + T::TWO * x0 * y0 + T::TWO * x1 * y1 + x1 * y0);
        if x0 < x_min {
            x_min = x0;
        }
        if x0 > x_max {
            x_max = x0;
        }
        if y0 < y_min {
            y_min = y0;
        }
        if y0 > y_max {
            y_max = y0;
        }
    }
    a = a / T::TWO;
    sx = sx / T::from_f64(6.0);
    sy = sy / T::from_f64(6.0);
    sxx = sxx / T::from_f64(12.0);
    syy = syy / T::from_f64(12.0);
    sxy = sxy / T::from_f64(24.0);
    if a == T::ZERO {
        return Err(Error::ZeroArea);
    }
    if a < T::ZERO {
        a = -a;
        sx = -sx;
        sy = -sy;
        sxx = -sxx;
        syy = -syy;
        sxy = -sxy;
    }
    let (cx, cy) = (sx / a, sy / a);
    finish(Local {
        ox,
        oy,
        area: a,
        cx,
        cy,
        ixx: sxx - a * cy * cy,
        iyy: syy - a * cx * cx,
        ixy: sxy - a * cx * cy,
        x_min,
        x_max,
        y_min,
        y_max,
        zpx: None,
        zpy: None,
    })
}
