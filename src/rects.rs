//! Sections that are a union of rectangles with sides parallel to the axes (crate-internal).
//!
//! Design point S8 (`PLAN.md`). Written in the seed of the crate. The rows of the hollow
//! rectangle, the I shape, the channel, the tee, the angle and the Z shape give the rectangles
//! of their frame to [`section_of_rects`]. The rectangles do not overlap, and the lower-left
//! corner of their bounding box is the origin.
//!
//! The second moments are sums of positive parts about the centroid (the parallel-axis rule),
//! so a thin wall loses no accuracy. The plastic moduli use the exact equal-area line: the
//! area on one side of a line is a piecewise linear function of the position of the line.
//! Source: textbook mechanics of materials (`read: none`).

use crate::float::Float;
use crate::input::Error;
use crate::section::{Local, Section, finish};

/// The largest number of rectangles of one shape.
pub(crate) const MAX_RECTS: usize = 4;

/// The rectangle `[x, x + w] x [y, y + h]`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect<T> {
    pub x: T,
    pub y: T,
    pub w: T,
    pub h: T,
}

impl<T: Float> Rect<T> {
    /// `(start, size, width)`: the extent of the rectangle across a line (`horizontal`: a line
    /// `y = c`, else a line `x = c`) and its width along that line.
    fn span(&self, horizontal: bool) -> (T, T, T) {
        if horizontal {
            (self.y, self.h, self.w)
        } else {
            (self.x, self.w, self.h)
        }
    }
}

/// The section of a union of at most [`MAX_RECTS`] rectangles that do not overlap. Every
/// field is filled; `zpx` and `zpy` are `Some`.
///
/// # Errors
///
/// [`Error::OutOfRange`], by the range rule of `crate::section::finish`.
pub(crate) fn section_of_rects<T: Float>(rects: &[Rect<T>]) -> Result<Section<T>, Error> {
    debug_assert!(!rects.is_empty() && rects.len() <= MAX_RECTS);
    let twelve = T::from_f64(12.0);
    let (mut area, mut sx, mut sy) = (T::ZERO, T::ZERO, T::ZERO);
    let (mut x_max, mut y_max) = (T::ZERO, T::ZERO);
    for r in rects {
        let a = r.w * r.h;
        area += a;
        sx += a * (r.x + r.w * T::HALF);
        sy += a * (r.y + r.h * T::HALF);
        if r.x + r.w > x_max {
            x_max = r.x + r.w;
        }
        if r.y + r.h > y_max {
            y_max = r.y + r.h;
        }
    }
    let (cx, cy) = (sx / area, sy / area);
    let (mut ixx, mut iyy, mut ixy) = (T::ZERO, T::ZERO, T::ZERO);
    for r in rects {
        let a = r.w * r.h;
        let dx = r.x + r.w * T::HALF - cx;
        let dy = r.y + r.h * T::HALF - cy;
        ixx += r.w * r.h * r.h * r.h / twelve + a * dy * dy;
        iyy += r.h * r.w * r.w * r.w / twelve + a * dx * dx;
        ixy += a * dx * dy;
    }
    finish(Local {
        ox: T::ZERO,
        oy: T::ZERO,
        area,
        cx,
        cy,
        ixx,
        iyy,
        ixy,
        x_min: T::ZERO,
        x_max,
        y_min: T::ZERO,
        y_max,
        zpx: Some(plastic_modulus(rects, area, true)?),
        zpy: Some(plastic_modulus(rects, area, false)?),
    })
}

/// The plastic modulus about the equal-area line (`horizontal`: the line `y = c`, the modulus
/// `zpx`; else the line `x = c`, the modulus `zpy`): the sum of the first moments of the two
/// halves about that line.
fn plastic_modulus<T: Float>(rects: &[Rect<T>], area: T, horizontal: bool) -> Result<T, Error> {
    let c = equal_area_line(rects, area, horizontal)?;
    let mut z = T::ZERO;
    for r in rects {
        let (lo, size, width) = r.span(horizontal);
        z += width * abs_moment(lo, size, c);
    }
    Ok(z)
}

/// The integral of `|s - c|` for `s` from `lo` to `lo + size`. The size is used as given, so a
/// thin part far from the line keeps its accuracy.
fn abs_moment<T: Float>(lo: T, size: T, c: T) -> T {
    let hi = lo + size;
    if c <= lo {
        size * ((lo - c) + size * T::HALF)
    } else if c >= hi {
        size * ((c - lo) - size * T::HALF)
    } else {
        ((c - lo) * (c - lo) + (hi - c) * (hi - c)) * T::HALF
    }
}

/// The position `c` of the line with half of the area on each side. Between two neighbour
/// ends of the rectangles the area below the line is linear in `c`, so `c` is exact.
fn equal_area_line<T: Float>(rects: &[Rect<T>], area: T, horizontal: bool) -> Result<T, Error> {
    let half = area * T::HALF;
    // The ends of the rectangles across the line, sorted (insertion sort, no allocation).
    let mut cuts = [T::ZERO; 2 * MAX_RECTS];
    let mut n = 0;
    for r in rects {
        let (lo, size, _) = r.span(horizontal);
        for v in [lo, lo + size] {
            let i = cuts.iter().take(n).position(|&cut| cut > v).unwrap_or(n);
            let tail = cuts
                .get_mut(i..=n)
                .ok_or(Error::OutOfRange { name: "zpx" })?;
            tail.rotate_right(1);
            *tail.first_mut().ok_or(Error::OutOfRange { name: "zpx" })? = v;
            n += 1;
        }
    }
    let mut below = T::ZERO;
    let cuts = cuts.get(..n).ok_or(Error::OutOfRange { name: "zpx" })?;
    for (&a, &b) in cuts.iter().zip(cuts.iter().skip(1)) {
        if b <= a {
            continue;
        }
        let mut width = T::ZERO;
        for r in rects {
            let (lo, size, w) = r.span(horizontal);
            if lo <= a && lo + size >= b {
                width += w;
            }
        }
        let piece = width * (b - a);
        if below + piece >= half {
            return Ok(a + (half - below) / width);
        }
        below += piece;
    }
    cuts.last()
        .copied()
        .ok_or(Error::OutOfRange { name: "zpx" })
}

#[cfg(test)]
mod tests {
    use super::{Rect, section_of_rects};

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect<f64> {
        Rect { x, y, w, h }
    }

    #[test]
    fn one_rectangle() {
        let s = section_of_rects(&[rect(0.0, 0.0, 2.0, 6.0)]).unwrap();
        assert_eq!((s.area, s.cx, s.cy), (12.0, 1.0, 3.0));
        assert_eq!((s.ixx, s.iyy, s.ixy), (36.0, 4.0, 0.0));
        assert_eq!((s.zpx, s.zpy), (Some(18.0), Some(6.0)));
    }

    #[test]
    fn tee_of_two_rectangles() {
        // Flange [0, 4] x [3, 4], stem [1.5, 2.5] x [0, 3]. The equal-area line y = 3.125 is in
        // the flange; by hand zpx = 3 * 1.625 + 4 * (0.125^2 + 0.875^2) / 2.
        let s = section_of_rects(&[rect(0.0, 3.0, 4.0, 1.0), rect(1.5, 0.0, 1.0, 3.0)]).unwrap();
        assert_eq!((s.area, s.cx), (7.0, 2.0));
        assert_eq!(s.ixy, 0.0);
        assert_eq!(s.zpx, Some(6.4375));
        assert_eq!(s.zpy, Some(4.75));
        assert_eq!((s.c_left, s.c_right), (2.0, 2.0));
        assert!((s.cy - 18.5 / 7.0).abs() < 1e-15);
        // Parallel-axis rule by hand: 4/12 + 4 (3.5 - cy)^2 + 27/12 + 3 (1.5 - cy)^2.
        let (top, stem) = (3.5 - 18.5 / 7.0, 1.5 - 18.5 / 7.0);
        let ixx = 4.0 / 12.0 + 4.0 * top * top + 27.0 / 12.0 + 3.0 * stem * stem;
        assert!((s.ixx - ixx).abs() < 1e-14);
    }

    #[test]
    fn angle_has_a_negative_product_of_inertia() {
        // Legs [0, 3] x [0, 1] and [0, 1] x [1, 3]: equal legs, so the first principal axis is
        // at 45 degrees.
        let s = section_of_rects(&[rect(0.0, 0.0, 3.0, 1.0), rect(0.0, 1.0, 1.0, 2.0)]).unwrap();
        assert_eq!(s.area, 5.0);
        assert!(s.ixy < 0.0);
        assert!((s.ixx - s.iyy).abs() < 1e-14);
        assert!((s.theta - core::f64::consts::FRAC_PI_4).abs() < 1e-14);
        // The equal-area lines: 3 c = 2.5 below y = c, and the same in x.
        assert!((s.zpx.unwrap() - s.zpy.unwrap()).abs() < 1e-14);
    }

    #[test]
    fn thin_walls_keep_their_accuracy() {
        // A box 1 x 1 with a wall of 1e-9: area = 4 t (1 - t) to the last bits.
        let t = 1e-9;
        let s = section_of_rects(&[
            rect(0.0, 0.0, 1.0, t),
            rect(0.0, 1.0 - t, 1.0, t),
            rect(0.0, t, t, 1.0 - 2.0 * t),
            rect(1.0 - t, t, t, 1.0 - 2.0 * t),
        ])
        .unwrap();
        let area = 4.0 * t * (1.0 - t);
        assert!((s.area - area).abs() <= 4.0 * f64::EPSILON * area);
        assert!((s.zpx.unwrap() - s.zpy.unwrap()).abs() <= 8.0 * f64::EPSILON * s.zpx.unwrap());
    }
}
