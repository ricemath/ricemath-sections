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
    /// An I shape with independently specified top and bottom flanges.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names the first nonfinite or nonpositive dimension
    /// in parameter order. Then the sum of flange thicknesses must be less than
    /// `depth` (error name `"top_thickness"`), and `web_thickness` must be less
    /// than each flange width (error name `"web_thickness"`).
    ///
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// let shape = IShape::new(10.0_f64, 6.0, 1.0, 4.0, 0.5, 0.5)?;
    /// assert_eq!(shape.bottom_width(), 4.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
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
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names the first nonfinite or nonpositive dimension
    /// in parameter order. Then `flange_thickness` must be less than half of
    /// `depth`, and `web_thickness` must be less than `flange_width`; errors name
    /// `"flange_thickness"` and `"web_thickness"`, respectively.
    ///
    /// ```
    /// use ricemath_sections::i_shape::IShape;
    /// let shape = IShape::symmetric(10.0_f32, 6.0, 1.0, 0.5)?;
    /// assert_eq!(shape.top_width(), shape.bottom_width());
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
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
    pub fn depth(&self) -> T {
        self.depth
    }

    /// The top flange width along x.
    pub fn top_width(&self) -> T {
        self.top_width
    }

    /// The top flange thickness along y.
    pub fn top_thickness(&self) -> T {
        self.top_thickness
    }

    /// The bottom flange width along x.
    pub fn bottom_width(&self) -> T {
        self.bottom_width
    }

    /// The bottom flange thickness along y.
    pub fn bottom_thickness(&self) -> T {
        self.bottom_thickness
    }

    /// The web thickness along x.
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
