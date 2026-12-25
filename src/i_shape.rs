//! I shapes with parallel flanges; symmetric shapes can include circular root fillets.
//!
//! The bounding box is `[0, max(top_width, bottom_width)] x [0, depth]`.
//! Both flanges and the web share its vertical centreline. Properties are sums of
//! three rectangles and, when present, four fillets about the centroid. Plastic
//! moduli use exact equal-area lines. Source: textbook closed forms (`read: none`); see `spec/i_shape.yaml`.

use crate::float::Float;
use crate::hollow_box_ellipse::symmetric;
use crate::input::{Error, check_length, check_less, check_wall};
use crate::rects::{Rect, section_of_rects};
use crate::section::{Local, Section, Shape, finish};

/// An I shape with two centred flanges and a web, with optional symmetric root fillets.
///
/// The origin is the lower-left corner of the bounding box. Section properties
/// sum the bottom flange, web and top flange as disjoint rectangles, plus
/// four root fillets when constructed with [`Self::symmetric_filleted`].
///
/// ```
/// use ricemath_sections::i_shape::IShape;
/// use ricemath_sections::Shape;
/// let s = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.section()?;
/// assert_eq!(s.area, 16.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IShape<T> {
    depth: T,
    top_width: T,
    top_thickness: T,
    bottom_width: T,
    bottom_thickness: T,
    web_thickness: T,
    root_radius: T,
}

impl<T: Float> IShape<T> {
    /// The thin-wall shear centre's y coordinate in the bounding-box frame.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    ///
    /// Use the flange and web midline model. The x coordinate is the common
    /// centreline, `max(top_width, bottom_width) / 2`. The result has the input
    /// length unit. This is a thin-wall approximation, including for stocky
    /// inputs accepted by the constructor; the web contributes no flange inertia.
    /// Root fillets do not alter this thin-wall model.
    /// Extreme dimensions can cause floating-point overflow or underflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// let shape = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?;
    /// assert!((shape.shear_centre_y() - 5.0).abs() < 1e-12);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::warping_constant`] uses the same thin-wall midlines.
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/i_shape.md#ishapeshear_centre_y`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn shear_centre_y(&self) -> T {
        let (h, i1, i2) = self.warping_terms();
        self.bottom_thickness / T::TWO + h * (i1 / (i1 + i2))
    }

    /// The thin-wall sectorial warping constant, in the input length unit^6.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    ///
    /// Use the open flange and web midlines, with sectorial coordinates
    /// normalized at the shear centre. With flange midline spacing `h` and
    /// flange inertias `I1 = tt * bt^3 / 12`, `I2 = tb * bb^3 / 12`, this is
    /// `h^2 * I1 * I2 / (I1 + I2)`. Equal flanges give `tf * bf^3 * h^2 / 24`.
    /// This thin-wall approximation does not model solid-section warping.
    /// Root fillets do not alter this thin-wall model.
    /// Extreme dimensions can cause floating-point overflow or underflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// let shape = IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?;
    /// assert!((shape.warping_constant() - 729.0).abs() < 1e-12);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::shear_centre_y`] gives the pole's y coordinate.
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/i_shape.md#ishapewarping_constant`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn warping_constant(&self) -> T {
        let (h, i1, i2) = self.warping_terms();
        h * h * (i1 / (i1 + i2)) * i2
    }

    fn warping_terms(&self) -> (T, T, T) {
        let h = self.depth - self.top_thickness / T::TWO - self.bottom_thickness / T::TWO;
        let i1 = self.top_thickness * self.top_width * self.top_width * self.top_width
            / T::from_f64(12.0);
        let i2 = self.bottom_thickness * self.bottom_width * self.bottom_width * self.bottom_width
            / T::from_f64(12.0);
        (h, i1, i2)
    }

    /// An I shape with independently specified top and bottom flanges.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for unequal flanges; use [`Self::symmetric`] when both flanges match.
    /// Give `depth`, both flange widths and thicknesses, and `web_thickness`
    /// in one length unit, all finite and greater than 0. Flange thicknesses
    /// must sum to less than the total depth; the web must be narrower than
    /// each flange. Depth includes both flanges, not only the clear web height.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names the first nonfinite or nonpositive dimension
    /// in parameter order. Then the sum of flange thicknesses must be less than
    /// `depth` (error name `"top_thickness"`), and `web_thickness` must be less
    /// than each flange width (error name `"web_thickness"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.bottom_width(), 4.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::symmetric`] takes one shared flange size;
    /// [`Self::depth`] returns the total depth.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishapenew`.
    pub fn new(
        depth: T,
        top_width: T,
        top_thickness: T,
        bottom_width: T,
        bottom_thickness: T,
        web_thickness: T,
    ) -> Result<Self, Error> {
        check_length("depth", depth)?;
        check_length("top_width", top_width)?;
        check_length("top_thickness", top_thickness)?;
        check_length("bottom_width", bottom_width)?;
        check_length("bottom_thickness", bottom_thickness)?;
        check_length("web_thickness", web_thickness)?;
        check_less("top_thickness", top_thickness + bottom_thickness, depth)?;
        check_less("web_thickness", web_thickness, top_width)?;
        check_less("web_thickness", web_thickness, bottom_width)?;
        Ok(Self {
            depth,
            top_width,
            top_thickness,
            bottom_width,
            bottom_thickness,
            web_thickness,
            root_radius: T::ZERO,
        })
    }

    /// An I shape with equal top and bottom flanges.
    ///
    /// Stores the same dimensions as `new(depth, bf, tf, bf, tf, tw)`.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Use for equal flanges; use [`Self::new`] for independent flange sizes.
    /// Give total `depth`, `flange_width`, `flange_thickness`, and `web_thickness`
    /// in one length unit, all finite and greater than 0. Require
    /// `2 * flange_thickness < depth` and `web_thickness < flange_width`.
    /// Do not pass clear web height as total depth; equality at either limit
    /// is invalid.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names the first nonfinite or nonpositive dimension
    /// in parameter order. Then `flange_thickness` must be less than half of
    /// `depth`, and `web_thickness` must be less than `flange_width`; errors name
    /// `"flange_thickness"` and `"web_thickness"`, respectively.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::symmetric(10.0_f32, 6.0, 1.0, 0.5)?;
    /// assert_eq!(shape.top_width(), shape.bottom_width());
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] accepts unequal flanges;
    /// [`Self::top_width`] returns the stored flange width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishapesymmetric`.
    pub fn symmetric(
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
            top_width: flange_width,
            top_thickness: flange_thickness,
            bottom_width: flange_width,
            bottom_thickness: flange_thickness,
            web_thickness,
            root_radius: T::ZERO,
        })
    }

    /// A symmetric I shape with four circular root fillets.
    ///
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    ///
    /// Give the dimensions of [`Self::symmetric`] and a positive root radius.
    /// Each fillet adds an r by r square minus a quarter disc between web and
    /// flange. Require `2*r < depth - 2*flange_thickness` and
    /// `2*r < flange_width - web_thickness`; tangency at either limit is invalid.
    ///
    /// # Errors
    ///
    /// Checks [`Self::symmetric`] first, then returns [`Error::InvalidInput`]
    /// named `"root_radius"` for a nonfinite, nonpositive or excessive radius.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// let s = IShape::symmetric_filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?;
    /// assert_eq!(s.root_radius(), 0.4);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::symmetric`] gives sharp corners; [`Self::root_radius`] reads r.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishapesymmetric_filleted`.
    pub fn symmetric_filleted(
        depth: T,
        flange_width: T,
        flange_thickness: T,
        web_thickness: T,
        root_radius: T,
    ) -> Result<Self, Error> {
        let mut shape = Self::symmetric(depth, flange_width, flange_thickness, web_thickness)?;
        check_length("root_radius", root_radius)?;
        check_wall(
            "root_radius",
            root_radius,
            depth - T::TWO * flange_thickness,
        )?;
        check_wall("root_radius", root_radius, flange_width - web_thickness)?;
        shape.root_radius = root_radius;
        Ok(shape)
    }

    /// The root radius, or zero for sharp corners.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the radius in the constructor's length unit. Only
    /// [`Self::symmetric_filleted`] stores a positive value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// assert_eq!(IShape::symmetric(10.0_f64, 6.0, 1.0, 0.5)?.root_radius(), 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::symmetric_filleted`] adds root fillets.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn root_radius(&self) -> T {
        self.root_radius
    }

    /// The total depth along y.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the overall height, including both flanges, in the constructor's
    /// length unit; use [`Self::top_thickness`] for only the top flange. The
    /// value is finite, positive, and greater than the sum of flange thicknesses.
    /// Do not use it as the clear web height.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.depth(), 10.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::top_thickness`] returns the top flange thickness;
    /// [`Self::bottom_thickness`] returns the bottom flange thickness.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn depth(&self) -> T {
        self.depth
    }

    /// The top flange width along x.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the top flange width in the constructor's length unit; use
    /// [`Self::bottom_width`] for the other flange. It is finite, positive, and
    /// greater than the web thickness. Do not assume the two widths match
    /// unless the shape was built with [`Self::symmetric`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.top_width(), 6.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::bottom_width`] returns the other flange width;
    /// [`Self::web_thickness`] returns the web width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn top_width(&self) -> T {
        self.top_width
    }

    /// The top flange thickness along y.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the top flange thickness in the constructor's length unit; use
    /// [`Self::bottom_thickness`] for the other flange. It is finite and positive;
    /// the two thicknesses sum to less than the depth. Do not confuse thickness
    /// along y with flange width along x.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.top_thickness(), 1.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::bottom_thickness`] returns the other flange thickness;
    /// [`Self::top_width`] returns the top flange width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn top_thickness(&self) -> T {
        self.top_thickness
    }

    /// The bottom flange width along x.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the bottom flange width in the constructor's length unit; use
    /// [`Self::top_width`] for the other flange. It is finite, positive, and
    /// greater than the web thickness. Do not assume this is the bounding-box
    /// width when the top flange is wider.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.bottom_width(), 4.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::top_width`] returns the other flange width;
    /// [`Self::web_thickness`] returns the web width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn bottom_width(&self) -> T {
        self.bottom_width
    }

    /// The bottom flange thickness along y.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the bottom flange thickness in the constructor's length unit; use
    /// [`Self::top_thickness`] for the other flange. It is finite and positive;
    /// the two thicknesses sum to less than the depth. Do not confuse thickness
    /// along y with flange width along x.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.bottom_thickness(), 0.5);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::top_thickness`] returns the other flange thickness;
    /// [`Self::bottom_width`] returns the bottom flange width.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn bottom_thickness(&self) -> T {
        self.bottom_thickness
    }

    /// The web thickness along x.
    ///
    /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
    ///
    /// # Usage
    ///
    /// Read the web width along x in the constructor's length unit; use
    /// [`Self::depth`] for total height along y. This value is finite, positive,
    /// and less than each flange width. Do not confuse web thickness with
    /// the clear web height between flanges.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.web_thickness(), 0.5);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::depth`] returns the total height;
    /// [`Self::top_thickness`] returns a flange thickness.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/i_shape.md#ishape-accessors`.
    pub fn web_thickness(&self) -> T {
        self.web_thickness
    }
}

impl<T: Float> Shape<T> for IShape<T> {
    /// Sums the bottom flange, web and top flange about their common centroid.
    /// Adds four root fillets when present. Both plastic moduli use exact
    /// equal-area axes; symmetry fixes these axes for filleted shapes.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] when a result is nonfinite or a required positive
    /// result is smaller than the smallest normal value of `T`.
    fn section(&self) -> Result<Section<T>, Error> {
        if self.root_radius > T::ZERO {
            let (d, b, t, w, r) = (
                self.depth,
                self.top_width,
                self.top_thickness,
                self.web_thickness,
                self.root_radius,
            );
            let four = T::from_f64(4.0);
            let h = d - T::TWO * t;
            let yf = (d - t) / T::TWO;
            let a = (T::ONE - T::PI / four) * r * r;
            let s1 = r * r * r / T::from_f64(6.0);
            let s2 = (T::ONE / T::from_f64(3.0) - T::PI / T::from_f64(16.0)) * r * r * r * r;
            let dy = d / T::TWO - t - r;
            let dx = w / T::TWO + r;
            let ixx = T::TWO * b * t * (t * t / T::from_f64(12.0) + yf * yf)
                + w * h * h * h / T::from_f64(12.0)
                + four * (a * dy * dy + T::TWO * dy * s1 + s2);
            let iyy = T::TWO * t * b * b * b / T::from_f64(12.0)
                + h * w * w * w / T::from_f64(12.0)
                + four * (a * dx * dx - T::TWO * dx * s1 + s2);
            return finish(Local {
                ox: T::ZERO,
                oy: T::ZERO,
                area: T::TWO * b * t + w * h + four * a,
                cx: b / T::TWO,
                cy: d / T::TWO,
                ixx,
                iyy,
                ixy: T::ZERO,
                x_min: T::ZERO,
                x_max: b,
                y_min: T::ZERO,
                y_max: d,
                zpx: Some(T::TWO * b * t * yf + w * h * h / four + four * (a * dy + s1)),
                zpy: Some(t * b * b / T::TWO + h * w * w / four + four * (a * dx - s1)),
            });
        }
        let width = if self.top_width > self.bottom_width {
            self.top_width
        } else {
            self.bottom_width
        };
        let xc = width / T::TWO;
        let rects = [
            Rect {
                x: xc - self.bottom_width / T::TWO,
                y: T::ZERO,
                w: self.bottom_width,
                h: self.bottom_thickness,
            },
            Rect {
                x: xc - self.web_thickness / T::TWO,
                y: self.bottom_thickness,
                w: self.web_thickness,
                h: self.depth - self.bottom_thickness - self.top_thickness,
            },
            Rect {
                x: xc - self.top_width / T::TWO,
                y: self.depth - self.top_thickness,
                w: self.top_width,
                h: self.top_thickness,
            },
        ];
        section_of_rects(&rects).map(symmetric)
    }
}

impl<T: Float> IShape<T> {
    /// A symmetric I shape with flanges thickening linearly toward the web.
    ///
    /// Precision: evaluates exact parts in the caller's type, through `libm`.
    /// # Usage
    /// All dimensions are finite positive lengths in one unit, as in the sharp
    /// constructor. Slope is finite, dimensionless and nonnegative; zero preserves the sharp result.
    /// Thickness is measured at the free flange edge, increasing toward the web; twice the root thickness must be less than depth.
    /// Area uses unit², moments unit⁴ and moduli unit³. Nonzero additions return
    /// no plastic moduli; the bounding-box frame remains unchanged.
    /// # Errors
    /// [`Error::InvalidInput`] for sharp dimensions first, then invalid
    /// `slope`; [`Error::OutOfRange`] for unrepresentable properties.
    /// # Examples
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// use ricemath_sections::Shape;
    /// let s = IShape::symmetric_tapered(10.0_f64, 6.0, 1.0, 0.5, 0.1)?.section()?;
    /// assert!(s.area > 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`Self::symmetric`], [`Shape::section`].
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/i_shape.md#ishapesymmetric_tapered`. Open gap: derived in src/tapered.rs, not written out here as a full derivation; no source text was read.
    pub fn symmetric_tapered(
        depth: T,
        flange_width: T,
        flange_thickness: T,
        web_thickness: T,
        slope: T,
    ) -> Result<impl Shape<T>, Error> {
        let sharp = Self::symmetric(depth, flange_width, flange_thickness, web_thickness)?;
        let run = (flange_width - web_thickness) / T::TWO;
        let r = crate::tapered::root(depth, flange_thickness, run, slope)?;
        let section = if slope == T::ZERO {
            sharp.section()?
        } else {
            let (d, b, t, z) = (depth, flange_width, flange_thickness, T::ZERO);
            let right = b - run;
            crate::polygon::polygon(&[
                [z, z],
                [b, z],
                [b, t],
                [right, r],
                [right, d - r],
                [b, d - t],
                [b, d],
                [z, d],
                [z, d - t],
                [run, d - r],
                [run, r],
                [z, t],
            ])?
        };
        Ok(crate::tapered::Tapered { section })
    }
}
