//! I shapes with parallel flanges and sharp corners, of equal or unequal dimensions.
//!
//! The bounding box is `[0, max(top_width, bottom_width)] x [0, depth]`.
//! Both flanges and the web share its vertical centreline. Properties are sums of
//! three rectangles about the centroid; plastic moduli use their exact equal-area
//! lines. Source: textbook closed forms (`read: none`); see `spec/i_shape.yaml`.

use crate::float::Float;
use crate::input::{Error, check_length, check_less, check_wall};
use crate::rects::{Rect, section_of_rects};
use crate::section::{Section, Shape};

/// An I shape with two centred flanges and a web, without fillets or taper.
///
/// The origin is the lower-left corner of the bounding box. Section properties
/// sum the bottom flange, web and top flange as disjoint rectangles.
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
}

impl<T: Float> IShape<T> {
    /// The thin-wall shear centre's y coordinate in the bounding-box frame.
    ///
    /// # Usage
    ///
    /// Use the flange and web midline model. The x coordinate is the common
    /// centreline, `max(top_width, bottom_width) / 2`. The result has the input
    /// length unit. This is a thin-wall approximation, including for stocky
    /// inputs accepted by the constructor; the web contributes no flange inertia.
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
    pub fn shear_centre_y(&self) -> T {
        let (h, i1, i2) = self.warping_terms();
        self.bottom_thickness / T::TWO + h * (i1 / (i1 + i2))
    }

    /// The thin-wall sectorial warping constant, in the input length unit^6.
    ///
    /// # Usage
    ///
    /// Use the open flange and web midlines, with sectorial coordinates
    /// normalized at the shear centre. With flange midline spacing `h` and
    /// flange inertias `I1 = tt * bt^3 / 12`, `I2 = tb * bb^3 / 12`, this is
    /// `h^2 * I1 * I2 / (I1 + I2)`. Equal flanges give `tf * bf^3 * h^2 / 24`.
    /// This thin-wall approximation does not model solid-section warping.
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
        })
    }

    /// An I shape with equal top and bottom flanges.
    ///
    /// Stores the same dimensions as `new(depth, bf, tf, bf, tf, tw)`.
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
        })
    }

    /// The total depth along y.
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
    pub fn depth(&self) -> T {
        self.depth
    }

    /// The top flange width along x.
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
    pub fn top_width(&self) -> T {
        self.top_width
    }

    /// The top flange thickness along y.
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
    pub fn top_thickness(&self) -> T {
        self.top_thickness
    }

    /// The bottom flange width along x.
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
    pub fn bottom_width(&self) -> T {
        self.bottom_width
    }

    /// The bottom flange thickness along y.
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
    pub fn bottom_thickness(&self) -> T {
        self.bottom_thickness
    }

    /// The web thickness along x.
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
    pub fn web_thickness(&self) -> T {
        self.web_thickness
    }
}

impl<T: Float> Shape<T> for IShape<T> {
    /// Sums the bottom flange, web and top flange about their common centroid.
    /// Both plastic moduli use exact equal-area lines of these rectangles.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfRange`] when a result is nonfinite or a required positive
    /// result is smaller than the smallest normal value of `T`.
    fn section(&self) -> Result<Section<T>, Error> {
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
        section_of_rects(&rects)
    }
}
