//! Allocation-free batches with the same arithmetic and errors as scalar sections.
use crate::input::check_finite;
use crate::section::{Local, finish};
use crate::{Error, Float, Rectangle, Section};
use core::fmt;
use kernel::{PolygonSums, at, polygon_edge, polygon_scale, rectangle_terms};
mod kernel;

/// Maximum number of lanes held on the stack at once.
pub const BATCH_CHUNK: usize = 64;
/// A batch layout fault; returned before any output is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An argument has the wrong length.
    LengthMismatch {
        /// Argument name.
        argument: &'static str,
        /// Required length.
        expected: usize,
        /// Actual length.
        found: usize,
    },
    /// Coordinates cannot be divided into equal polygon lanes.
    VertexLayout {
        /// Coordinate count.
        len: usize,
        /// Polygon count.
        polygons: usize,
    },
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                argument,
                expected,
                found,
            } => write!(f, "{argument}: expected length {expected}, found {found}"),
            Self::VertexLayout { len, polygons } => {
                write!(f, "{len} coordinates cannot form {polygons} polygons")
            }
        }
    }
}
impl core::error::Error for BatchError {}
fn length(argument: &'static str, expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            argument,
            expected,
            found,
        })
    }
}
fn gather<T: Float>(row: &[T], start: usize, checks: &[Result<(), Error>]) -> [T; BATCH_CHUNK] {
    let mut values = [T::ZERO; BATCH_CHUNK];
    for ((dest, &value), check) in values.iter_mut().zip(row.iter().skip(start)).zip(checks) {
        if check.is_ok() {
            *dest = value;
        }
    }
    values
}
/// Computes polygons in vertex-major layout: vertex `i`, lane `k` is at `i * polygons + k`.
/// Each output is bit-identical to [`crate::polygon::polygon`], including lane errors.
///
/// # Errors
/// Returns [`BatchError`] for unequal coordinate lengths, an output length other than
/// `polygons`, or coordinates not divisible by `polygons`. Zero polygons require empty inputs.
/// Lane errors follow the scalar vertex-count, coordinate, area and result checks.
/// ```
/// use ricemath_sections::batch::polygon_batch;
/// let mut out = [Err(ricemath_sections::Error::ZeroArea)];
/// polygon_batch(&[0.0_f64, 2.0, 0.0], &[0.0, 0.0, 2.0], 1, &mut out)?;
/// assert_eq!(out[0].as_ref().map(|s| s.area), Ok(2.0));
/// # Ok::<(), ricemath_sections::batch::BatchError>(())
/// ```
pub fn polygon_batch<T: Float>(
    x: &[T],
    y: &[T],
    polygons: usize,
    out: &mut [Result<Section<T>, Error>],
) -> Result<(), BatchError> {
    length("y", x.len(), y.len())?;
    if (polygons == 0 && !x.is_empty()) || (polygons != 0 && x.len() % polygons != 0) {
        return Err(BatchError::VertexLayout {
            len: x.len(),
            polygons,
        });
    }
    length("out", polygons, out.len())?;
    if polygons == 0 {
        return Ok(());
    }
    let vertices = x.len() / polygons;
    for (chunk, dest) in out.chunks_mut(BATCH_CHUNK).enumerate() {
        let start = chunk * BATCH_CHUNK;
        let mut checks = [if vertices < 3 {
            Err(Error::TooFewVertices { count: vertices })
        } else {
            Ok(())
        }; BATCH_CHUNK];
        for (xs, ys) in x.chunks_exact(polygons).zip(y.chunks_exact(polygons)) {
            for ((check, &a), &b) in checks
                .iter_mut()
                .zip(xs.iter().skip(start))
                .zip(ys.iter().skip(start))
            {
                *check = check
                    .and_then(|()| check_finite("vertices", a))
                    .and_then(|()| check_finite("vertices", b));
            }
        }
        let (ox, oy) = (gather(x, start, &checks), gather(y, start, &checks));
        let mut acc = PolygonSums {
            lanes: [[T::ZERO; 10]; BATCH_CHUNK],
        };
        let rows = x.chunks_exact(polygons).zip(y.chunks_exact(polygons));
        let next = rows.clone().skip(1).chain(rows.clone().take(1));
        for ((xs, ys), (nx, ny)) in rows.zip(next) {
            let g = |v| gather(v, start, &checks);
            polygon_edge(&ox, &oy, &g(xs), &g(ys), &g(nx), &g(ny), &mut acc);
        }
        polygon_scale(&mut acc);
        for (i, ((dest, sums), check)) in dest.iter_mut().zip(acc.lanes).zip(checks).enumerate() {
            *dest = check.and_then(|()| polygon_finish(sums, at(&ox, i), at(&oy, i)));
        }
    }
    Ok(())
}
fn polygon_finish<T: Float>(
    [a, sx, sy, sxx, syy, sxy, x_min, x_max, y_min, y_max]: [T; 10],
    ox: T,
    oy: T,
) -> Result<Section<T>, Error> {
    if a == T::ZERO {
        return Err(Error::ZeroArea);
    }
    let (cx, cy) = (sx / a, sy / a);
    section(
        [ox, oy],
        [
            a,
            cx,
            cy,
            sxx - a * cy * cy,
            syy - a * cx * cx,
            sxy - a * cx * cy,
        ],
        [x_min, x_max, y_min, y_max],
        [None, None],
    )
}
/// Computes rectangle lanes, bit-identical to `Rectangle::new(..)?.section()`.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before writing if height or output length
/// differs from width length. Each lane retains the scalar input and result errors.
/// ```
/// use ricemath_sections::batch::rectangle_batch;
/// let mut out = [Err(ricemath_sections::Error::ZeroArea)];
/// rectangle_batch(&[2.0_f64], &[3.0], &mut out)?;
/// assert_eq!(out[0].as_ref().map(|s| s.area), Ok(6.0));
/// # Ok::<(), ricemath_sections::batch::BatchError>(())
/// ```
pub fn rectangle_batch<T: Float>(
    width: &[T],
    height: &[T],
    out: &mut [Result<Section<T>, Error>],
) -> Result<(), BatchError> {
    length("height", width.len(), height.len())?;
    length("out", width.len(), out.len())?;
    for ((ws, hs), dest) in width
        .chunks(BATCH_CHUNK)
        .zip(height.chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
    {
        let mut checks = [Ok(()); BATCH_CHUNK];
        for ((check, &w), &h) in checks.iter_mut().zip(ws).zip(hs) {
            *check = Rectangle::new(w, h).map(|_| ());
        }
        let (b, h) = (gather(ws, 0, &checks), gather(hs, 0, &checks));
        let [mut a, mut x, mut y, mut xx, mut yy, mut px, mut py] = [[T::ZERO; BATCH_CHUNK]; 7];
        rectangle_terms(
            (&b, &h),
            &mut a,
            &mut x,
            &mut y,
            &mut xx,
            &mut yy,
            &mut px,
            &mut py,
        );
        for (i, (dest, check)) in dest.iter_mut().zip(checks).enumerate() {
            *dest = check.and_then(|()| {
                section(
                    [T::ZERO; 2],
                    [
                        at(&a, i),
                        at(&x, i),
                        at(&y, i),
                        at(&xx, i),
                        at(&yy, i),
                        T::ZERO,
                    ],
                    [T::ZERO, at(&b, i), T::ZERO, at(&h, i)],
                    [Some(at(&px, i)), Some(at(&py, i))],
                )
            });
        }
    }
    Ok(())
}
/// Reports the lane kernel selected for this build.
/// ```
/// assert_eq!(ricemath_sections::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

fn section<T: Float>(
    [ox, oy]: [T; 2],
    [area, cx, cy, ixx, iyy, ixy]: [T; 6],
    [x_min, x_max, y_min, y_max]: [T; 4],
    [zpx, zpy]: [Option<T>; 2],
) -> Result<Section<T>, Error> {
    finish(Local {
        ox,
        oy,
        area,
        cx,
        cy,
        ixx,
        iyy,
        ixy,
        x_min,
        x_max,
        y_min,
        y_max,
        zpx,
        zpy,
    })
}
