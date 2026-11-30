//! Weighted sum of turned and moved parts, with no allocation.
//!
//! A part is turned by `angle` (counterclockwise) about the origin of its own frame, then
//! moved by `(dx, dy)`. The weight is 1 for a solid part, -1 for a hole, and a modular ratio
//! for a part of another material. One pass about the centroid of the first part (the local
//! origin): `S0 = sum w A`, `S1 = sum w A p`, `S2 = sum (w I_turned + w A p p^T)`, where
//! `I_turned` is [`rotate`]`(I, -angle)` and `p` is the turned centroid relative to the local
//! origin. The centroidal moments are `S2 - S0 c c^T`. The bounding box is the axis-aligned
//! box of the turned bounding boxes of the parts with `weight > 0`. `zpx` and `zpy` are
//! `None`. The frame of the result is the frame of the caller.
//!
//! Source: textbook closed forms of the parallel-axis rule; no source text was read
//! (`read: none`).

use crate::float::Float;
use crate::input::{Error, check_finite};
use crate::section::{Local, Section, finish};
use crate::transform::{Moments, rotate};

/// Accumulator of weighted, turned and moved parts, in the frame of the caller.
///
/// It holds the part count, the local origin, six sums and the bounding box, and allocates
/// nothing. The local origin is the centroid of the first part after its turn and move.
/// [`section`](Self::section) returns `zpx` and `zpy` as `None`.
///
/// # Example
///
/// ```
/// use ricemath_sections::composite::Composite;
/// use ricemath_sections::{Rectangle, Shape};
/// let part = Rectangle::new(2.0_f64, 1.0)?.section()?;
/// let mut c = Composite::new();
/// c.add(&part, 0.0, 0.0, 0.0, 1.0)?;
/// assert_eq!(c.section()?.area, 2.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Composite<T> {
    count: u32,
    ox: T,
    oy: T,
    s0: T,
    s1x: T,
    s1y: T,
    sxx: T,
    syy: T,
    sxy: T,
    x_min: T,
    x_max: T,
    y_min: T,
    y_max: T,
}

impl<T: Float> Composite<T> {
    /// An empty accumulator. The frame is the frame of the caller; every sum is 0.
    ///
    /// # Errors
    ///
    /// [`section`](Self::section) returns [`Error::ZeroArea`] until [`add`](Self::add) accepts
    /// a part. `new` itself does not fail.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::composite::Composite;
    /// use ricemath_sections::Error;
    /// assert_eq!(Composite::<f64>::new().section(), Err(Error::ZeroArea));
    /// ```
    pub fn new() -> Self {
        Self {
            count: 0,
            ox: T::ZERO,
            oy: T::ZERO,
            s0: T::ZERO,
            s1x: T::ZERO,
            s1y: T::ZERO,
            sxx: T::ZERO,
            syy: T::ZERO,
            sxy: T::ZERO,
            // Inverted until the first part with weight > 0, so that corner replaces it.
            x_min: T::MAX,
            x_max: -T::MAX,
            y_min: T::MAX,
            y_max: -T::MAX,
        }
    }

    /// Turns `part` by `angle` about the origin of its own frame, moves it by `(dx, dy)`, and
    /// adds it with `weight`.
    ///
    /// The moments added in the fixed frame are [`rotate`]`(I, -angle)`. The parallel-axis
    /// terms use the turned centroid relative to the local origin. A part with `weight > 0`
    /// extends the bounding box by its four turned corners,
    /// `[cx - c_left, cx + c_right] x [cy - c_bottom, cy + c_top]`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] named `"dx"`, `"dy"` or `"angle"` when that value is not
    /// finite, then named `"weight"` when the weight is not finite or is 0. A refused part
    /// changes nothing.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::composite::Composite;
    /// use ricemath_sections::{Error, Rectangle, Shape};
    /// let part = Rectangle::new(1.0_f64, 1.0)?.section()?;
    /// let mut c = Composite::new();
    /// assert!(matches!(
    ///     c.add(&part, 0.0, 0.0, 0.0, 0.0),
    ///     Err(Error::InvalidInput { name: "weight", .. })
    /// ));
    /// c.add(&part, 4.0, 0.0, 0.0, 1.0)?;
    /// assert_eq!(c.section()?.cx, 4.5);
    /// # Ok::<(), Error>(())
    /// ```
    pub fn add(
        &mut self,
        part: &Section<T>,
        dx: T,
        dy: T,
        angle: T,
        weight: T,
    ) -> Result<(), Error> {
        check_finite("dx", dx)?;
        check_finite("dy", dy)?;
        check_finite("angle", angle)?;
        if !weight.is_finite() || weight == T::ZERO {
            return Err(Error::InvalidInput {
                name: "weight",
                reason: "must be finite and not 0",
            });
        }
        let c = angle.cos();
        let s = angle.sin();
        let (gx, gy) = placed(dx, dy, c, s, part.cx, part.cy);
        if self.count == 0 {
            self.ox = gx;
            self.oy = gy;
        }
        let turned = rotate(
            Moments {
                ixx: part.ixx,
                iyy: part.iyy,
                ixy: part.ixy,
            },
            -angle,
        );
        let area = weight * part.area;
        let px = gx - self.ox;
        let py = gy - self.oy;
        // Left to right, as in the oracle `composite`: the fixture factor k uses this order.
        self.s0 = self.s0 + area;
        self.s1x = self.s1x + area * px;
        self.s1y = self.s1y + area * py;
        self.sxx = self.sxx + weight * turned.ixx + area * py * py;
        self.syy = self.syy + weight * turned.iyy + area * px * px;
        self.sxy = self.sxy + weight * turned.ixy + area * px * py;
        if weight > T::ZERO {
            let x0 = part.cx - part.c_left;
            let x1 = part.cx + part.c_right;
            let y0 = part.cy - part.c_bottom;
            let y1 = part.cy + part.c_top;
            for (u, v) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
                let (x, y) = placed(dx, dy, c, s, u, v);
                self.cover(x - self.ox, y - self.oy);
            }
        }
        self.count += 1;
        Ok(())
    }

    /// The summed section in the frame of the caller.
    ///
    /// The centroid relative to the local origin is `S1 / S0`, and the centroidal moments are
    /// `S2 - S0 c c^T`. `zpx` and `zpy` are `None` (no closed form for a general composite).
    ///
    /// # Errors
    ///
    /// [`Error::ZeroArea`] when no part was added, or the weighted area is not greater than 0.
    /// [`Error::OutOfRange`] when a result is not finite, a positive result is below the
    /// smallest normal value, or the centroid lies outside the bounding box.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::composite::Composite;
    /// use ricemath_sections::{Rectangle, Shape};
    /// let outer = Rectangle::new(2.0_f64, 2.0)?.section()?;
    /// let hole = Rectangle::new(1.0, 1.0)?.section()?;
    /// let mut c = Composite::new();
    /// c.add(&outer, 0.0, 0.0, 0.0, 1.0)?;
    /// c.add(&hole, 0.5, 0.5, 0.0, -1.0)?;
    /// let s = c.section()?;
    /// assert_eq!(s.area, 3.0);
    /// assert_eq!((s.zpx, s.zpy), (None, None));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn section(&self) -> Result<Section<T>, Error> {
        if self.count == 0 || !(self.s0 > T::ZERO) {
            return Err(Error::ZeroArea);
        }
        let cx = self.s1x / self.s0;
        let cy = self.s1y / self.s0;
        finish(Local {
            ox: self.ox,
            oy: self.oy,
            area: self.s0,
            cx,
            cy,
            ixx: self.sxx - self.s0 * cy * cy,
            iyy: self.syy - self.s0 * cx * cx,
            ixy: self.sxy - self.s0 * cx * cy,
            x_min: self.x_min,
            x_max: self.x_max,
            y_min: self.y_min,
            y_max: self.y_max,
            zpx: None,
            zpy: None,
        })
    }

    fn cover(&mut self, x: T, y: T) {
        if x < self.x_min {
            self.x_min = x;
        }
        if x > self.x_max {
            self.x_max = x;
        }
        if y < self.y_min {
            self.y_min = y;
        }
        if y > self.y_max {
            self.y_max = y;
        }
    }
}

/// The same value as [`Composite::new`]: an empty accumulator in the frame of the caller,
/// with every sum 0. [`Composite::section`] returns [`Error::ZeroArea`].
///
/// # Example
///
/// ```
/// use ricemath_sections::composite::Composite;
/// use ricemath_sections::Error;
/// assert_eq!(Composite::<f64>::default().section(), Err(Error::ZeroArea));
/// ```
impl<T: Float> Default for Composite<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// A point `(u, v)` of the part frame, turned about the origin and then moved by `(dx, dy)`.
fn placed<T: Float>(dx: T, dy: T, c: T, s: T, u: T, v: T) -> (T, T) {
    (dx + c * u - s * v, dy + s * u + c * v)
}
