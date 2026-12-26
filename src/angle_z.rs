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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for an L section with possibly unequal legs; use [`Self::equal`] for equal legs.
    /// All inputs are finite, positive lengths in one unit, with `thickness` less
    /// than both `leg_x` and `leg_y`. Leg lengths include the shared corner; do not
    /// subtract the thickness from either leg before calling.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive dimension, checked
    /// in parameter order, then for `thickness >= leg_x` or `thickness >= leg_y`
    /// (named `"thickness"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::{Angle, Shape};
    /// let s = Angle::new(4.0_f64, 3.0, 1.0)?.section()?;
    /// assert_eq!(s.area, 6.0);
    /// assert!(s.ixy < 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::equal`] constructs equal legs; [`Shape::section`] computes section properties.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#anglenew`.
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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for equal horizontal and vertical legs; use [`Self::new`] for unequal legs.
    /// `leg` and `thickness` are finite, positive lengths in one unit, with
    /// `thickness < leg`. The leg includes the shared corner; zero thickness
    /// and thickness equal to the leg are invalid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for nonfinite or nonpositive `leg`, then
    /// `thickness`, or for `thickness >= leg` (named `"thickness"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::{Angle, Shape};
    /// let s = Angle::equal(3.0_f64, 1.0)?.section()?;
    /// assert_eq!(s.area, 5.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] accepts independent leg lengths; [`Shape::section`] computes section properties.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#angleequal`.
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
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the full x extent, including the corner, in the input length unit.
    /// The result is finite and positive, and exceeds [`Self::thickness`].
    /// Use [`Self::leg_y`] for the vertical leg; do not treat this as the clear length.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Angle;
    /// let shape = Angle::new(4.0_f64, 3.0, 1.0).unwrap();
    /// assert_eq!(shape.leg_x(), 4.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::leg_y`] reads the vertical leg; [`Self::thickness`] reads the shared thickness.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#angle-accessors`.
    pub fn leg_x(&self) -> T {
        self.leg_x
    }
    /// The vertical leg length.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the full y extent, including the corner, in the input length unit.
    /// The result is finite and positive, and exceeds [`Self::thickness`].
    /// Use [`Self::leg_x`] for the horizontal leg; do not subtract the corner twice.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Angle;
    /// let shape = Angle::new(4.0_f64, 3.0, 1.0).unwrap();
    /// assert_eq!(shape.leg_y(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::leg_x`] reads the horizontal leg; [`Self::thickness`] reads the shared thickness.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#angle-accessors`.
    pub fn leg_y(&self) -> T {
        self.leg_y
    }
    /// The uniform thickness of both legs.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the leg thickness in the input length unit. It is finite, positive,
    /// and less than both leg lengths. Use [`Self::leg_x`] or [`Self::leg_y`]
    /// for overall extents; thickness is not a clear leg length.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::Angle;
    /// let shape = Angle::new(4.0_f64, 3.0, 1.0).unwrap();
    /// assert_eq!(shape.thickness(), 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::leg_x`] reads the horizontal extent; [`Self::leg_y`] reads the vertical extent.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#angle-accessors`.
    pub fn thickness(&self) -> T {
        self.thickness
    }

    /// Returns the thin-wall shear centre at the meeting point of the leg midlines.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    ///
    /// Coordinates use the input frame and length unit. The thin-wall angle has
    /// zero warping constant; this midline model does not include corner effects.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::angle_z::Angle;
    /// let a = Angle::new(4.0_f64, 3.0, 0.5).unwrap();
    /// assert_eq!(a.shear_centre(), [0.25, 0.25]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Shape::section`] computes the area centroid, which generally differs.
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#angleshear_centre`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn shear_centre(&self) -> [T; 2] {
        [self.thickness * T::HALF; 2]
    }
}

impl<T: Float> Shape<T> for Angle<T> {
    /// Sums the horizontal leg and the remaining vertical leg, including both
    /// plastic moduli. Returns [`Error::OutOfRange`] if a result is out of range.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for a Z section with the bottom flange left and top flange right.
    /// All inputs are finite, positive lengths in one unit; `flange_thickness`
    /// is less than `depth / 2`, and `web_thickness` is less than `flange_width`.
    /// Depth includes both flanges, and flange width includes the web; do not
    /// pass clear dimensions. Use [`crate::Channel::new`] for flanges on the same side.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive dimension in
    /// parameter order, then for `flange_thickness >= depth / 2` (named
    /// `"flange_thickness"`), then for `web_thickness >= flange_width` (named
    /// `"web_thickness"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::{ZShape, Shape};
    /// let s = ZShape::new(6.0_f64, 3.0, 1.0, 0.5)?.section()?;
    /// assert_eq!(s.area, 8.0);
    /// assert_eq!(s.cy, 3.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::Channel::new`] constructs a channel; [`Shape::section`] computes section properties.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#zshapenew`.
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
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the overall y extent in the input length unit. It is finite, positive,
    /// and greater than twice [`Self::flange_thickness`]. Use that accessor for
    /// flange thickness; this depth includes both flanges, not just the clear web.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::ZShape;
    /// let shape = ZShape::new(6.0_f64, 3.0, 1.0, 0.5).unwrap();
    /// assert_eq!(shape.depth(), 6.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::flange_thickness`] reads flange thickness; [`Self::flange_width`] reads flange width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#zshape-accessors`.
    pub fn depth(&self) -> T {
        self.depth
    }
    /// The width of each flange along x, including the web thickness.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read one flange width in the input length unit. It is finite, positive,
    /// and greater than [`Self::web_thickness`]. This includes the web; it is
    /// not the overall x extent of the Z section. Use [`Self::depth`] for the y extent.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::ZShape;
    /// let shape = ZShape::new(6.0_f64, 3.0, 1.0, 0.5).unwrap();
    /// assert_eq!(shape.flange_width(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::web_thickness`] reads web thickness; [`Self::depth`] reads total depth.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#zshape-accessors`.
    pub fn flange_width(&self) -> T {
        self.flange_width
    }
    /// The thickness of each flange along y.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read one flange thickness in the input length unit. It is finite,
    /// positive, and less than half [`Self::depth`]. Do not confuse it with
    /// [`Self::web_thickness`], which is measured along x.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::ZShape;
    /// let shape = ZShape::new(6.0_f64, 3.0, 1.0, 0.5).unwrap();
    /// assert_eq!(shape.flange_thickness(), 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::web_thickness`] reads web thickness; [`Self::depth`] reads total depth.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#zshape-accessors`.
    pub fn flange_thickness(&self) -> T {
        self.flange_thickness
    }
    /// The web thickness along x.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the web thickness in the input length unit. It is finite, positive,
    /// and less than [`Self::flange_width`]. Do not confuse it with
    /// [`Self::flange_thickness`], which is measured along y.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::ZShape;
    /// let shape = ZShape::new(6.0_f64, 3.0, 1.0, 0.5).unwrap();
    /// assert_eq!(shape.web_thickness(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::flange_thickness`] reads flange thickness; [`Self::flange_width`] reads flange width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/angle_z.md#zshape-accessors`.
    pub fn web_thickness(&self) -> T {
        self.web_thickness
    }

    /// Returns the thin-wall shear centre, equal to the centroid by point symmetry.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    ///
    /// Coordinates use the input frame and length unit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::angle_z::ZShape;
    /// let z = ZShape::new(6.0_f64, 3.0, 1.0, 0.5).unwrap();
    /// assert_eq!(z.shear_centre(), [2.75, 3.0]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::warping_constant`] uses this pole; [`Shape::section`] computes the centroid.
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#zshapeshear_centre`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn shear_centre(&self) -> [T; 2] {
        [
            self.flange_width - self.web_thickness * T::HALF,
            self.depth * T::HALF,
        ]
    }

    /// Returns the thin-wall midline warping constant in length units to power six.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    ///
    /// Integrates the mean-normalized sectorial coordinate squared over three
    /// straight wall midlines, with the pole at [`Self::shear_centre`]. Flange
    /// midlines run from each free edge to the web midline. This model excludes
    /// finite-thickness corner effects. Extreme dimensions can overflow or underflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::angle_z::ZShape;
    /// let z = ZShape::new(6.0_f64, 3.0, 1.0, 0.5).unwrap();
    /// assert!(z.warping_constant() > 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::shear_centre`] gives the pole; [`Shape::section`] gives area moments.
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#zshapewarping_constant`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn warping_constant(&self) -> T {
        let b = self.flange_width - self.web_thickness * T::HALF;
        let h = self.depth - self.flange_thickness;
        let flange = self.flange_thickness * b;
        let web = self.web_thickness * h;
        let area = T::TWO * flange + web;
        let omega = b * (h * T::HALF);
        // Raw endpoint values are 0, omega, omega, 0. Normalize without
        // subtracting nearly equal values when the web dominates the area.
        let free = -omega * ((flange + web) / area);
        let junction = omega * (flange / area);
        T::TWO * sectorial_segment(flange, free, junction)
            + sectorial_segment(web, junction, junction)
    }
}

fn sectorial_segment<T: Float>(wall_area: T, a: T, b: T) -> T {
    wall_area * ((a * a + a * b + b * b) / T::from_u32(3))
}

impl<T: Float> Shape<T> for ZShape<T> {
    /// Sums bottom flange, clear web and top flange, including both plastic
    /// moduli. Returns [`Error::OutOfRange`] if a result is out of range.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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

impl<T: Float> Angle<T> {
    /// An angle with one circular reentrant root.
    ///
    /// Precision: evaluates exact parts in the caller's type, through `libm`.
    /// # Usage
    /// All dimensions are finite positive lengths in one unit, as in the sharp
    /// constructor. Radius is finite and nonnegative; zero preserves the sharp result.
    /// Each radius must fit strictly within the clear overhang and web height.
    /// Area uses unit², moments unit⁴ and moduli unit³. Nonzero additions return
    /// no plastic moduli; the bounding-box frame remains unchanged.
    /// # Errors
    /// [`Error::InvalidInput`] for sharp dimensions first, then invalid
    /// `root_radius`; [`Error::OutOfRange`] for unrepresentable properties.
    /// # Examples
    /// ```
    /// use ricemath_sections::angle_z::Angle;
    /// use ricemath_sections::Shape;
    /// let s = Angle::filleted(6.0_f64, 10.0, 0.5, 0.4)?.section()?;
    /// assert!(s.area > 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`Self::new`], [`Shape::section`].
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/angle_z.md#anglefilleted`. Open gap: derived in src/fillets.rs, not written out as a full derivation in this method file; no source text was read.
    pub fn filleted(
        leg_x: T,
        leg_y: T,
        thickness: T,
        root_radius: T,
    ) -> Result<impl Shape<T>, Error> {
        let sharp = Self::new(leg_x, leg_y, thickness)?;
        crate::fillets::check_radius(root_radius, leg_x - thickness, leg_y - thickness)?;
        crate::fillets::add(
            sharp.section()?,
            root_radius,
            &[(thickness, thickness, T::ONE, T::ONE)],
        )
    }
}
