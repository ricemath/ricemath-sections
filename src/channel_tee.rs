//! The channel (C) and the tee (T), with sharp corners.
//!
//! Each shape is a union of rectangles given to `crate::rects::section_of_rects`, in the order
//! of its spec file (`spec/channel.yaml`, `spec/tee.yaml`). Source: textbook closed forms
//! (`read: none`); the fixtures `channel` and `tee` check them (routes O and P).

use crate::float::Float;
use crate::input::{Error, check_length, check_less, check_wall};
use crate::rects::{Rect, section_of_rects};
use crate::section::{Section, Shape};

/// A channel: a web on the left and two flanges to the right.
///
/// Frame: bottom flange `[0, bf] x [0, tf]`, top flange `[0, bf] x [d - tf, d]`, web `[0, tw] x [tf, d - tf]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Channel<T> {
    depth: T,
    flange_width: T,
    flange_thickness: T,
    web_thickness: T,
}

impl<T: Float> Channel<T> {
    /// A channel with checked dimensions.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when a dimension is NaN, infinite or not greater than 0
    /// (checked in parameter order), when `flange_thickness` is not less than half of `depth`, or when
    /// `web_thickness` is not less than `flange_width`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::channel_tee::Channel;
    /// use ricemath_sections::Shape;
    /// let s = Channel::new(10.0_f64, 4.0, 1.0, 1.0)?.section()?;
    /// assert_eq!(s.area, 16.0);
    /// assert_eq!(s.cy, 5.0);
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

    /// The depth (along y).
    pub fn depth(&self) -> T {
        self.depth
    }

    /// The flange width (along x).
    pub fn flange_width(&self) -> T {
        self.flange_width
    }

    /// The flange thickness.
    pub fn flange_thickness(&self) -> T {
        self.flange_thickness
    }

    /// The web (or stem) thickness.
    pub fn web_thickness(&self) -> T {
        self.web_thickness
    }
}

impl<T: Float> Shape<T> for Channel<T> {
    /// Area `2 bf tf + tw (d - 2 tf)`; centroid `y = d/2`; all fields from `section_of_rects`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (d, bf, tf, tw) = (
            self.depth,
            self.flange_width,
            self.flange_thickness,
            self.web_thickness,
        );
        let z = T::ZERO;
        let two = T::from_f64(2.0);
        let rects = [
            Rect {
                x: z,
                y: z,
                w: bf,
                h: tf,
            },
            Rect {
                x: z,
                y: d - tf,
                w: bf,
                h: tf,
            },
            Rect {
                x: z,
                y: tf,
                w: tw,
                h: d - two * tf,
            },
        ];
        section_of_rects(&rects)
    }
}

/// A tee: a flange on top and a stem down the middle.
///
/// Frame: flange `[0, bf] x [d - tf, d]`, stem `[bf/2 - tw/2, bf/2 + tw/2] x [0, d - tf]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tee<T> {
    depth: T,
    flange_width: T,
    flange_thickness: T,
    web_thickness: T,
}

impl<T: Float> Tee<T> {
    /// A tee with checked dimensions.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when a dimension is NaN, infinite or not greater than 0
    /// (checked in parameter order), when `flange_thickness` is not less than `depth`, or when
    /// `web_thickness` is not less than `flange_width`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_sections::channel_tee::Tee;
    /// use ricemath_sections::Shape;
    /// let s = Tee::new(10.0_f64, 4.0, 1.0, 2.0)?.section()?;
    /// assert_eq!(s.area, 22.0);
    /// assert_eq!(s.cx, 2.0);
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
        check_less("flange_thickness", flange_thickness, depth)?;
        check_less("web_thickness", web_thickness, flange_width)?;
        Ok(Self {
            depth,
            flange_width,
            flange_thickness,
            web_thickness,
        })
    }

    /// The depth (along y).
    pub fn depth(&self) -> T {
        self.depth
    }

    /// The flange width (along x).
    pub fn flange_width(&self) -> T {
        self.flange_width
    }

    /// The flange thickness.
    pub fn flange_thickness(&self) -> T {
        self.flange_thickness
    }

    /// The web (or stem) thickness.
    pub fn web_thickness(&self) -> T {
        self.web_thickness
    }
}

impl<T: Float> Shape<T> for Tee<T> {
    /// Area `bf tf + tw (d - tf)`; centroid `x = bf/2`; all fields from `section_of_rects`.
    fn section(&self) -> Result<Section<T>, Error> {
        let (d, bf, tf, tw) = (
            self.depth,
            self.flange_width,
            self.flange_thickness,
            self.web_thickness,
        );
        let z = T::ZERO;
        let two = T::from_f64(2.0);
        let rects = [
            Rect {
                x: z,
                y: d - tf,
                w: bf,
                h: tf,
            },
            Rect {
                x: bf / two - tw / two,
                y: z,
                w: tw,
                h: d - tf,
            },
        ];
        section_of_rects(&rects)
    }
}
