//! Scalar arithmetic in the operation order of the single-section functions.
use super::BATCH_CHUNK;
use crate::Float;

pub(super) struct PolygonSums<T> {
    pub(super) lanes: [[T; 10]; BATCH_CHUNK],
}
pub(super) fn at<T: Float>(values: &[T], i: usize) -> T {
    values.get(i).copied().unwrap_or(T::ZERO)
}
pub(super) fn polygon_edge<T: Float>(
    ox: &[T],
    oy: &[T],
    x: &[T],
    y: &[T],
    next_x: &[T],
    next_y: &[T],
    acc: &mut PolygonSums<T>,
) {
    for (i, sums) in acc.lanes.iter_mut().take(x.len()).enumerate() {
        let [a, sx, sy, sxx, syy, sxy, xmin, xmax, ymin, ymax] = sums;
        let (x0, y0) = (at(x, i) - at(ox, i), at(y, i) - at(oy, i));
        let (x1, y1) = (at(next_x, i) - at(ox, i), at(next_y, i) - at(oy, i));
        let cr = x0 * y1 - x1 * y0;
        *a += cr;
        *sx += cr * (x0 + x1);
        *sy += cr * (y0 + y1);
        *sxx += cr * (y0 * y0 + y0 * y1 + y1 * y1);
        *syy += cr * (x0 * x0 + x0 * x1 + x1 * x1);
        *sxy += cr * (x0 * y1 + T::TWO * x0 * y0 + T::TWO * x1 * y1 + x1 * y0);
        if x0 < *xmin {
            *xmin = x0;
        }
        if x0 > *xmax {
            *xmax = x0;
        }
        if y0 < *ymin {
            *ymin = y0;
        }
        if y0 > *ymax {
            *ymax = y0;
        }
    }
}
pub(super) fn polygon_scale<T: Float>(acc: &mut PolygonSums<T>) {
    for [a, sx, sy, sxx, syy, sxy, ..] in &mut acc.lanes {
        *a = *a / T::TWO;
        *sx = *sx / T::from_f64(6.0);
        *sy = *sy / T::from_f64(6.0);
        *sxx = *sxx / T::from_f64(12.0);
        *syy = *syy / T::from_f64(12.0);
        *sxy = *sxy / T::from_f64(24.0);
        if *a < T::ZERO {
            *a = -*a;
            *sx = -*sx;
            *sy = -*sy;
            *sxx = -*sxx;
            *syy = -*syy;
            *sxy = -*sxy;
        }
    }
}
pub(super) fn rectangle_terms<T: Float>(
    (b, h): (&[T], &[T]),
    area: &mut [T],
    cx: &mut [T],
    cy: &mut [T],
    ixx: &mut [T],
    iyy: &mut [T],
    zpx: &mut [T],
    zpy: &mut [T],
) {
    for (i, a) in area.iter_mut().enumerate() {
        let (b, h) = (at(b, i), at(h, i));
        *a = b * h;
        for (dest, value) in [
            (&mut *cx, b * T::HALF),
            (&mut *cy, h * T::HALF),
            (&mut *ixx, b * h * h * h / T::from_f64(12.0)),
            (&mut *iyy, h * b * b * b / T::from_f64(12.0)),
            (&mut *zpx, b * h * h / T::from_f64(4.0)),
            (&mut *zpy, h * b * b / T::from_f64(4.0)),
        ] {
            if let Some(v) = dest.get_mut(i) {
                *v = value;
            }
        }
    }
}
