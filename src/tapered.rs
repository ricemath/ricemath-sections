//! Exact polygonal I and channel sections with sloping inner flange faces.
//!
//! Derivation (linear strips and Green's theorem; read: none, locator: missing):
//! on each overhang of length L, measured inward from the free edge,
//! flange thickness is t(x) = t_tip + slope*x. The extra area is a
//! right triangle of legs L and slope*L. At the web t_root = t_tip+slope*L.
//! The web fills the remaining clear height. Straight outline edges are
//! integrated exactly by the polygon kernel (Green's theorem), without a mesh.
//! Zero slope delegates to the existing sharp constructor to preserve all bits.
//! Positive slopes have no plastic moduli in this API. Root fillets combined
//! with taper, unequal I flanges, and tapered tees remain outside this module.

use crate::float::Float;
use crate::input::{Error, check_wall};
use crate::section::{Section, Shape};

/// A symmetric I or channel with tapered flanges, constructed by its tapered constructor.
///
/// Uses the sharp shape's bounding-box frame and caller length unit.
/// Area is in unit², second moments in unit⁴ and elastic moduli in unit³.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tapered<T> {
    pub(crate) section: Section<T>,
}

impl<T: Float> Tapered<T> {
    /// Returns the exact polygonal section properties computed at construction.
    ///
    /// # Usage
    /// Area is in unit², moments in unit⁴, and elastic moduli in unit³.
    /// Positive slopes have `zpx = zpy = None`.
    /// # Errors
    /// None here; constructors check input and result ranges.
    /// # Examples
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// let s = IShape::symmetric_tapered(10.0_f64, 6.0, 1.0, 0.5, 0.1)?.section()?;
    /// assert!(s.area > 16.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`crate::i_shape::IShape::symmetric_tapered`], [`crate::channel_tee::Channel::tapered`].
    pub fn section(&self) -> Result<Section<T>, Error> { Ok(self.section) }
}

impl<T: Float> Shape<T> for Tapered<T> {
    fn section(&self) -> Result<Section<T>, Error> { self.section() }
}

pub(crate) fn root<T: Float>(depth: T, tip: T, run: T, slope: T) -> Result<T, Error> {
    crate::fillets::nonnegative("slope", slope)?;
    let thickness = tip + slope * run;
    check_wall("slope", thickness, depth)?;
    Ok(thickness)
}
