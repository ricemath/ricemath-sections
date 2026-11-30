//! Sharp-cornered angles and Z sections, composed of disjoint rectangles.
//!
//! The bounding box starts at the origin. Centroidal moments use the parallel-axis
//! rule; plastic moduli use equal-area lines through the rectangle union.
//! Sources: textbook closed forms (`read: none`); see `spec/angle.yaml` and
//! `spec/z_shape.yaml` for formulas and validation routes.

use crate::float::Float;
use crate::input::{Error, check_length, check_less, check_wall};
use crate::rects::{Rect, section_of_rects};
use crate::section::{Section, Shape};

/// An L section: horizontal leg `[0, leg_x] x [0, t]`, vertical leg
/// `[0, t] x [t, leg_y]`. Moments sum these two rectangles; `ixy` is negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Angle<T> {
    leg_x: T,
    leg_y: T,
    thickness: T,
}

impl<T: Float> Angle<T> {
    /// Creates an angle with checked leg lengths and uniform thickness.
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] for a nonfinite or nonpositive dimension,
    /// checked in parameter order, then for thickness not less than either leg.
    ///
    /// ```
    /// use ricemath_sections::{angle_z::Angle, Shape};
    /// let s = Angle::new(4.0_f64, 3.0, 1.0)?.section()?;
    /// assert_eq!(s.area, 6.0);
    /// assert!(s.ixy < 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn new(leg_x: T, leg_y: T, thickness: T) -> Result<Self, Error> {
        check_length("leg_x", leg_x)?;
        check_length("leg_y", leg_y)?;
        check_length("thickness", thickness)?;
        check_less("thickness", thickness, leg_x)?;
        check_less("thickness", thickness, leg_y)?;
        Ok(Self {
            leg_x,
            leg_y,
            thickness,
        })
    }

    /// Creates an angle with equal legs in the same frame as [`Self::new`].
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] for nonfinite or nonpositive `leg`, then
    /// `thickness`, or for thickness not less than the leg.
    ///
    /// ```
    /// use ricemath_sections::{angle_z::Angle, Shape};
    /// let s = Angle::equal(3.0_f64, 1.0)?.section()?;
    /// assert_eq!(s.area, 5.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn equal(leg: T, thickness: T) -> Result<Self, Error> {
        check_length("leg", leg)?;
        check_length("thickness", thickness)?;
        check_less("thickness", thickness, leg)?;
        Ok(Self {
            leg_x: leg,
            leg_y: leg,
            thickness,
        })
    }

    /// The horizontal leg length.
    pub fn leg_x(&self) -> T {
        self.leg_x
    }
    /// The vertical leg length.
    pub fn leg_y(&self) -> T {
        self.leg_y
    }
    /// The uniform thickness of both legs.
    pub fn thickness(&self) -> T {
        self.thickness
    }
}

impl<T: Float> Shape<T> for Angle<T> {
    /// Sums the horizontal leg and the remaining vertical leg, including both
    /// plastic moduli. Returns [`Error::OutOfRange`] if a result is out of range.
    fn section(&self) -> Result<Section<T>, Error> {
        let (bx, by, t) = (self.leg_x, self.leg_y, self.thickness);
        let rects = [
            Rect {
                x: T::ZERO,
                y: T::ZERO,
                w: bx,
                h: t,
            },
            Rect {
                x: T::ZERO,
                y: t,
                w: t,
                h: by - t,
            },
        ];
        section_of_rects(&rects)
    }
}

/// A Z section with bottom flange to the left and top flange to the right.
/// The bottom flange is `[0, bf] x [0, tf]`, the web is
/// `[bf - tw, bf] x [tf, d - tf]`, and the top flange is
/// `[bf - tw, 2 bf - tw] x [d - tf, d]`. Their moments sum with positive `ixy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZShape<T> {
    depth: T,
    flange_width: T,
    flange_thickness: T,
    web_thickness: T,
}

impl<T: Float> ZShape<T> {
    /// Creates a Z section with equal flanges and checked dimensions.
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] for a nonfinite or nonpositive dimension
    /// in parameter order, then for flange thickness not less than half the
    /// depth, then for web thickness not less than flange width.
    ///
    /// ```
    /// use ricemath_sections::{angle_z::ZShape, Shape};
    /// let s = ZShape::new(6.0_f64, 3.0, 1.0, 0.5)?.section()?;
    /// assert_eq!(s.area, 8.0);
    /// assert_eq!(s.cy, 3.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    pub fn new(
        depth: T,
        flange_width: T,
        flange_thickness: T,
        web_thickness: T,
    ) -> Result<Self, Error> {
        check_length("depth", depth)?;
        check_length("flange_width", flange_width)?;
        check_length("flange_thickness", flange_thickness)?;
        check_length("web_thickness", web_thickness)?;
        check_wall("flange_thickness", flange_thickness, depth)?;
        check_less("web_thickness", web_thickness, flange_width)?;
        Ok(Self {
            depth,
            flange_width,
            flange_thickness,
            web_thickness,
        })
    }

    /// The total depth along y.
    pub fn depth(&self) -> T {
        self.depth
    }
    /// The width of each flange along x, including the web thickness.
    pub fn flange_width(&self) -> T {
        self.flange_width
    }
    /// The thickness of each flange along y.
    pub fn flange_thickness(&self) -> T {
        self.flange_thickness
    }
    /// The web thickness along x.
    pub fn web_thickness(&self) -> T {
        self.web_thickness
    }
}

impl<T: Float> Shape<T> for ZShape<T> {
    /// Sums bottom flange, clear web and top flange, including both plastic
    /// moduli. Returns [`Error::OutOfRange`] if a result is out of range.
    fn section(&self) -> Result<Section<T>, Error> {
        let (d, bf, tf, tw) = (
            self.depth,
            self.flange_width,
            self.flange_thickness,
            self.web_thickness,
        );
        let rects = [
            Rect {
                x: T::ZERO,
                y: T::ZERO,
                w: bf,
                h: tf,
            },
            Rect {
                x: bf - tw,
                y: tf,
                w: tw,
                h: d - T::TWO * tf,
            },
            Rect {
                x: bf - tw,
                y: d - tf,
                w: bf,
                h: tf,
            },
        ];
        section_of_rects(&rects)
    }
}
