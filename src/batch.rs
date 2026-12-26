//! Allocation-free batches with the same arithmetic and errors as scalar sections.
use crate::input::check_finite;
use crate::section::{Local, finish};
use crate::{Error, Float, Rectangle, Section};
use core::fmt;
use kernel::{PolygonSums, at, polygon_edge, polygon_scale, rectangle_terms};
pub(crate) mod kernel;
// Groups are origin; area/centroid/moments; bounds; plastic moduli.
macro_rules! section {
    ($ox:expr, $oy:expr; $a:expr, $cx:expr, $cy:expr, $xx:expr, $yy:expr, $xy:expr;
     $xmin:expr, $xmax:expr, $ymin:expr, $ymax:expr; $px:expr, $py:expr) => {
        finish(Local {
            ox: $ox, oy: $oy, area: $a, cx: $cx, cy: $cy,
            ixx: $xx, iyy: $yy, ixy: $xy,
            x_min: $xmin, x_max: $xmax, y_min: $ymin, y_max: $ymax,
            zpx: $px, zpy: $py,
        })
    };
}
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
        write!(f, "{self:?}")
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
/// Outputs match [`crate::polygon::polygon`] bit for bit, including errors.
///
/// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
///
/// # Usage
/// Use for many polygons with the same vertex count; use [`crate::polygon()`] for one polygon.
/// `x`, `y`: finite coordinates in one length unit, each of length `vertices * polygons`;
/// either vertex order; at least 3 vertices. `out` has one slot per polygon.
/// Common mistakes: a lane-major layout (one polygon after the other), or reading only the
/// returned `Result`: a bad polygon gives an `Err` in its own `out` slot. In `f32`, very large
/// or very small dimensions give [`crate::Error::OutOfRange`].
///
/// # Errors
/// [`BatchError::LengthMismatch`] when `y` and `x` differ in length, or `out` does not have
/// `polygons` slots. [`BatchError::VertexLayout`] when `x.len()` is not a multiple of
/// `polygons`, or `polygons` is 0 and `x` is not empty. Nothing is written then.
/// A lane holds [`crate::Error`]: `TooFewVertices` (under 3), `InvalidInput` (name
/// `"vertices"`, NaN or infinite), `ZeroArea` or `OutOfRange`.
///
/// # Examples
/// ```
/// use ricemath_sections::batch::polygon_batch;
/// let mut out = [Err(ricemath_sections::Error::ZeroArea)];
/// polygon_batch(&[0.0_f64, 2.0, 0.0], &[0.0, 0.0, 2.0], 1, &mut out)?;
/// assert_eq!(out[0].as_ref().map(|s| s.area), Ok(2.0));
/// # Ok::<(), ricemath_sections::batch::BatchError>(())
/// ```
///
/// # See also
/// [`crate::polygon()`] (one polygon), [`rectangle_batch`] (rectangles from width and height),
/// [`crate::polygon_plastic`] (plastic moduli, which this batch gives as `None`).
///
/// # References
///
/// Same method as `polygon`.
pub fn polygon_batch<T: Float>(
    x: &[T],
    y: &[T],
    polygons: usize,
    out: &mut [Result<Section<T>, Error>],
) -> Result<(), BatchError> {
    length("y", x.len(), y.len())?;
    length("out", polygons, out.len())?;
    if (polygons == 0 && !x.is_empty()) || (polygons != 0 && x.len() % polygons != 0) {
        return Err(BatchError::VertexLayout {
            len: x.len(),
            polygons,
        });
    }
    if polygons == 0 {
        return Ok(());
    }
    let vertices = x.len() / polygons;
    for (chunk, dest) in out.chunks_mut(BATCH_CHUNK).enumerate() {
        let start = chunk * BATCH_CHUNK;
        if vertices < 3 {
            dest.fill(Err(Error::TooFewVertices { count: vertices }));
            continue;
        }
        let mut checks = [Ok(()); BATCH_CHUNK];
        for (xs, ys) in x.chunks_exact(polygons).zip(y.chunks_exact(polygons)) {
            let coordinates = xs.iter().zip(ys).skip(start);
            for (check, (&a, &b)) in checks.iter_mut().zip(coordinates) {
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
            #[cfg(not(feature = "simd"))]
            polygon_edge(&ox, &oy, &g(xs), &g(ys), &g(nx), &g(ny), &mut acc);
            #[cfg(feature = "simd")]
            if crate::simd::enabled() {
                T::simd_edge([&ox, &oy, &g(xs), &g(ys), &g(nx), &g(ny)], &mut acc.lanes);
            } else {
                polygon_edge(&ox, &oy, &g(xs), &g(ys), &g(nx), &g(ny), &mut acc);
            }
        }
        #[cfg(not(feature = "simd"))]
        polygon_scale(&mut acc);
        #[cfg(feature = "simd")]
        if crate::simd::enabled() {
            T::simd_scale(&mut acc.lanes);
        } else {
            polygon_scale(&mut acc);
        }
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
    section!(ox, oy; a, cx, cy, sxx - a * cy * cy, syy - a * cx * cx, sxy - a * cx * cy;
             x_min, x_max, y_min, y_max; None, None)
}
/// Computes rectangle lanes, bit-identical to `Rectangle::new(..)?.section()`.
///
/// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
///
/// # Usage
/// Use for many solid rectangles; use [`Rectangle`] for one. `width` (along x) and `height`
/// (along y) are finite lengths greater than 0 in one length unit; `out` has the same length.
/// Common mistakes: mixed units, or reading only the returned `Result`: a bad rectangle gives
/// an `Err` in its own `out` slot. In `f32`, very large or small sizes give `OutOfRange`.
///
/// # Errors
/// [`BatchError::LengthMismatch`], before any write, when `height` or `out` differs in length
/// from `width`. A lane holds [`crate::Error`]: `InvalidInput` (name `"width"` or `"height"`:
/// NaN, infinite or not greater than 0) or `OutOfRange`.
///
/// # Examples
/// ```
/// use ricemath_sections::batch::rectangle_batch;
/// let mut out = [Err(ricemath_sections::Error::ZeroArea)];
/// rectangle_batch(&[2.0_f64], &[3.0], &mut out)?;
/// assert_eq!(out[0].as_ref().map(|s| s.area), Ok(6.0));
/// # Ok::<(), ricemath_sections::batch::BatchError>(())
/// ```
///
/// # See also
/// [`Rectangle`] (one rectangle), [`polygon_batch`] (any polygons, no plastic moduli),
/// [`batch_kernel`] (which lane kernel runs).
///
/// # References
///
/// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/batch.md#rectangle_batch`. Open gap: bulk form of `Shape::section` of `Rectangle`; that trait method is not an entry of this register yet; no source text was read.
pub fn rectangle_batch<T: Float>(
    width: &[T],
    height: &[T],
    out: &mut [Result<Section<T>, Error>],
) -> Result<(), BatchError> {
    length("height", width.len(), height.len())?;
    length("out", width.len(), out.len())?;
    let pairs = width.chunks(BATCH_CHUNK).zip(height.chunks(BATCH_CHUNK));
    for ((ws, hs), dest) in pairs.zip(out.chunks_mut(BATCH_CHUNK)) {
        let mut checks = [Ok(()); BATCH_CHUNK];
        for ((check, &w), &h) in checks.iter_mut().zip(ws).zip(hs) {
            *check = Rectangle::new(w, h).map(|_| ());
        }
        let (b, h) = (gather(ws, 0, &checks), gather(hs, 0, &checks));
        let mut terms = [[T::ZERO; BATCH_CHUNK]; 7];
        let [a, x, y, xx, yy, px, py] = &mut terms;
        #[cfg(not(feature = "simd"))]
        rectangle_terms((&b, &h), a, x, y, xx, yy, px, py);
        #[cfg(feature = "simd")]
        if crate::simd::enabled() {
            T::simd_rect((&b, &h), [a, x, y, xx, yy, px, py]);
        } else {
            rectangle_terms((&b, &h), a, x, y, xx, yy, px, py);
        }
        for (i, (dest, check)) in dest.iter_mut().zip(checks).enumerate() {
            *dest = check.and_then(|()| {
                let [a, x, y, xx, yy, px, py] = terms.each_ref().map(|v| at(v, i));
                section!(T::ZERO, T::ZERO; a, x, y, xx, yy, T::ZERO;
                         T::ZERO, at(&b, i), T::ZERO, at(&h, i); Some(px), Some(py))
            });
        }
    }
    Ok(())
}
/// Reports the lane kernel selected for this build.
///
/// Precision (owner decision D45): it computes no number, so the caller's type does not apply.
///
/// # Usage
/// Use to record or log which kernel the batch functions run. It takes no input.
/// Without the opt-in `simd` feature, the kernel is always `"scalar"`.
/// The names are `"scalar"`, `"x86-64-v3 avx2"` and `"aarch64 neon"`.
/// Common mistake: branching on the name for the results; use it as information only.
///
/// # Examples
/// ```
/// use ricemath_sections::batch::batch_kernel;
/// assert!(["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&batch_kernel()));
/// ```
///
/// # See also
/// [`polygon_batch`] (polygon lanes), [`rectangle_batch`] (rectangle lanes).
///
/// # References
///
/// definition. Method: `docs/methods/batch.md#batch_kernel`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
}
