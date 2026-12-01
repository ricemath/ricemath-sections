//! Scalar arithmetic in the operation order of the single-section functions.
use super::BATCH_CHUNK;
use crate::Float;

pub(crate) struct PolygonSums<T> {
    pub(crate) lanes: [[T; 10]; BATCH_CHUNK],
}
pub(crate) fn at<T: Float>(values: &[T], i: usize) -> T {
    values.get(i).copied().unwrap_or(T::ZERO)
}
pub(crate) fn polygon_edge<T: Float>(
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
        *xmin = if x0 < *xmin { x0 } else { *xmin };
        *xmax = if x0 > *xmax { x0 } else { *xmax };
        *ymin = if y0 < *ymin { y0 } else { *ymin };
        *ymax = if y0 > *ymax { y0 } else { *ymax };
    }
}
pub(crate) fn polygon_scale<T: Float>(acc: &mut PolygonSums<T>) {
    for sums in &mut acc.lanes {
        for (v, divisor) in sums.iter_mut().zip([2.0, 6.0, 6.0, 12.0, 12.0, 24.0]) {
            *v = *v / T::from_f64(divisor);
        }
        if at(sums, 0) < T::ZERO {
            for v in sums.iter_mut().take(6) {
                *v = -*v;
            }
        }
    }
}
pub(crate) fn rectangle_terms<T: Float>(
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
