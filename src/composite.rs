//! Weighted sum of turned and moved parts, with no allocation.
//!
//! A part is turned by `angle` about the origin of its own frame, then moved by `(dx, dy)`.
//! Weight `1` is solid, `-1` is a hole, and any other finite weight is a modular ratio.
//! One pass about the centroid of the first part (the local origin): `S0 = sum w A`,
//! `S1 = sum w A p`, `S2 = sum (w I_turned + w A p p^T)` with
//! `I_turned =` [`crate::transform::rotate`]`(I, -angle)`. Centroidal moments are
//! `S2 - S0 c c^T`. The bounding box is the turned boxes of the parts with `weight > 0`.
//! The result uses the caller's frame. `zpx` and `zpy` are `None`.
//!
//! Source: textbook closed forms; no source text was read (`read: none`).

use crate::float::Float;
use crate::input::{Error, check_finite};
use crate::section::{Local, Section, finish};
use crate::transform::{Moments, rotate};

/// Accumulator of weighted parts in the caller's frame. It allocates nothing.
///
/// It holds the part count, the local origin (the centroid of the first part after its turn
/// and move), the sums `S0`, `S1` and `S2`, and the bounding box. [`Self::section`] returns
/// `zpx` and `zpy` as `None`.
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
    /// An empty accumulator in the caller's frame. Every sum is 0.
    ///
    /// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
    ///
    /// # Usage
    /// Use to build a section from parts, with holes or two materials; for one outline given as
    /// vertices use [`polygon()`](crate::polygon()). It takes no input; choose `f32` or `f64` by type.
    /// Common mistake: calling [`Self::section`] before any [`Self::add`].
    ///
    /// # Errors
    /// Does not fail. [`Self::section`] returns [`Error::ZeroArea`] until a part is accepted.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{Composite, Error};
    /// assert_eq!(Composite::<f64>::new().section(), Err(Error::ZeroArea));
    /// ```
    ///
    /// # See also
    /// [`Self::add`] (adds a part), [`Self::section`] (the summed result),
    /// [`polygon()`](crate::polygon()) (one outline).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/composite.md#compositenew`.
    #[must_use]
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
            // Inverted until the first part with weight > 0, so the first corner replaces it.
            x_min: T::MAX,
            x_max: -T::MAX,
            y_min: T::MAX,
            y_max: -T::MAX,
        }
    }

    /// Turns `part` by `angle` about its own origin, moves it by `(dx, dy)` and adds `weight`.
    ///
    /// Moments in the fixed frame are [`crate::transform::rotate`]`(I, -angle)`, then the
    /// parallel-axis terms about the local origin. A part with `weight > 0` extends the
    /// bounding box by the four corners of
    /// `[cx - c_left, cx + c_right] x [cy - c_bottom, cy + c_top]`.
    ///
    /// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
    ///
    /// # Usage
    /// Use once for each part. `dx`, `dy`: finite, in the length unit of the parts. `angle`:
    /// finite radians, counterclockwise. `weight`: finite, not 0; 1 is solid, -1 a hole, else a
    /// modular ratio. Common mistakes: degrees; taking `(dx, dy)` as the new centroid (it moves
    /// the part's frame origin). For a turned non-rectangle the fibre distances are upper bounds.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for a non-finite `"dx"`, `"dy"` or `"angle"`, then for a
    /// `"weight"` that is not finite or is 0. A refused part changes nothing.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{Composite, Error, Rectangle, Shape};
    /// let part = Rectangle::new(1.0_f64, 1.0)?.section()?;
    /// let mut c = Composite::new();
    /// let bad = c.add(&part, 0.0, 0.0, 0.0, 0.0);
    /// assert!(matches!(bad, Err(Error::InvalidInput { name: "weight", .. })));
    /// c.add(&part, 4.0, 0.0, 0.0, 1.0)?;
    /// assert_eq!(c.section()?.cx, 4.5);
    /// # Ok::<(), Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::section`] (the summed result), [`Self::new`] (an empty sum),
    /// [`shift`](crate::shift) and [`rotate`](crate::rotate()) (moments only, one part).
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/composite.md#compositeadd`. Open gap: textbook parallel-axis sums; the derivation from the parallel-axis rule is not written out in this file; no source text was read.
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
        self.s0 += area;
        self.s1x += area * px;
        self.s1y += area * py;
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

    /// Summed section in the caller's frame: centroid `S1 / S0`, moments `S2 - S0 c c^T`.
    ///
    /// `zpx` and `zpy` are `None`.
    ///
    /// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
    ///
    /// # Usage
    /// Use after [`Self::add`] to read the result; it does not change the accumulator. Results
    /// are in the length unit of the parts (area in unit^2, second moments in unit^4).
    /// Common mistakes: expecting plastic moduli (use [`crate::polygon_plastic`] for a simple
    /// polygon), or a hole outside the solid parts. A weighted result is a transformed section.
    ///
    /// # Errors
    /// [`Error::ZeroArea`] when there is no part, or the weighted area is not greater than 0.
    /// [`Error::OutOfRange`] when a result is not finite, a positive result underflows, or the
    /// centroid lies outside the bounding box.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{Composite, Rectangle, Shape};
    /// let outer = Rectangle::new(2.0_f64, 2.0)?.section()?;
    /// let hole = Rectangle::new(1.0, 1.0)?.section()?;
    /// let mut c = Composite::new();
    /// c.add(&outer, 0.0, 0.0, 0.0, 1.0)?;
    /// c.add(&hole, 0.5, 0.5, 0.0, -1.0)?;
    /// let s = c.section()?;
    /// assert_eq!((s.area, s.zpx), (3.0, None));
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::add`] (adds a part), [`polygon()`](crate::polygon()) (one outline),
    /// [`principal`](crate::principal()) (principal moments from given moments).
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/composite.md#compositesection`. Open gap: textbook parallel-axis sums; the derivation is not written out in this file; no source text was read.
    pub fn section(&self) -> Result<Section<T>, Error> {
        if self.count == 0 || self.s0.partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Greater) {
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
        self.x_min = if x < self.x_min { x } else { self.x_min };
        self.x_max = if x > self.x_max { x } else { self.x_max };
        self.y_min = if y < self.y_min { y } else { self.y_min };
        self.y_max = if y > self.y_max { y } else { self.y_max };
    }
}

/// Same value as [`Composite::new`]: empty, caller's frame, every sum 0.
/// [`Composite::section`] returns [`Error::ZeroArea`].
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

// A point `(u, v)` of the part frame, turned about the origin and then moved by `(dx, dy)`.
fn placed<T: Float>(dx: T, dy: T, c: T, s: T, u: T, v: T) -> (T, T) {
    (dx + c * u - s * v, dy + s * u + c * v)
}
