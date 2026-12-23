//! Exact polygonal I and channel sections with sloping inner flange faces.
//!
//! Derivation (linear strips and Green's theorem; read: none, locator: missing):
//! on each overhang of length L, measured inward from the free edge,
//! flange thickness is `t(x) = t_tip + slope*x`. The extra area is a
//! right triangle of legs L and slope*L. At the web `t_root = t_tip+slope*L`.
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
pub(crate) struct Tapered<T> {
    pub(crate) section: Section<T>,
}

impl<T: Float> Shape<T> for Tapered<T> {
    fn section(&self) -> Result<Section<T>, Error> {
        Ok(self.section)
    }
}

pub(crate) fn root<T: Float>(depth: T, tip: T, run: T, slope: T) -> Result<T, Error> {
    crate::fillets::nonnegative("slope", slope)?;
    let thickness = tip + slope * run;
    check_wall("slope", thickness, depth)?;
    Ok(thickness)
}
