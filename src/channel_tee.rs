//! The channel (C) and the tee (T), with sharp corners.
//!
//! Each shape is a union of rectangles given to `crate::rects::section_of_rects`, in the order
//! of its spec file (`spec/channel.yaml`, `spec/tee.yaml`). Source: textbook closed forms
//! (`read: none`); the fixtures `channel` and `tee` check them (routes O and P).
//! Thin-wall shear centres and channel warping use midlines; independent sectorial
//! quadrature validates their closed forms in `tests/data/channel_warping.tsv` (O, S, P).

use crate::float::Float;
use crate::input::{Error, check_length, check_less, check_wall};
use crate::rects::{Rect, section_of_rects};
use crate::section::{Section, Shape};

/// Accessors named as the dimensions (the fields are private).
macro_rules! accessors {
    () => {
        /// The depth (along y).
        ///
        /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
        ///
        /// # Usage
        /// Use to read back this checked input of a channel or tee, in the length unit you gave.
        /// It is not a result field: [`Section`] (from `section()`) holds the computed properties.
        ///
        /// # Examples
        /// ```
        /// use ricemath_sections::{Channel, Tee};
        /// assert_eq!(Channel::new(10.0_f64, 4.0, 1.0, 0.5)?.depth(), 10.0);
        /// assert_eq!(Tee::new(10.0_f32, 4.0, 1.0, 0.5)?.depth(), 10.0);
        /// # Ok::<(), ricemath_sections::Error>(())
        /// ```
        ///
        /// # See also
        /// [`Self::flange_width`], [`Self::flange_thickness`], [`Self::web_thickness`] (the other dimensions).
        pub fn depth(&self) -> T {
            self.depth
        }
        /// The flange width (along x).
        ///
        /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
        ///
        /// # Usage
        /// Use to read back this checked input of a channel or tee, in the length unit you gave.
        /// It is not a result field: [`Section`] (from `section()`) holds the computed properties.
        ///
        /// # Examples
        /// ```
        /// use ricemath_sections::{Channel, Tee};
        /// assert_eq!(Channel::new(10.0_f64, 4.0, 1.0, 0.5)?.flange_width(), 4.0);
        /// assert_eq!(Tee::new(10.0_f32, 4.0, 1.0, 0.5)?.flange_width(), 4.0);
        /// # Ok::<(), ricemath_sections::Error>(())
        /// ```
        ///
        /// # See also
        /// [`Self::depth`], [`Self::flange_thickness`], [`Self::web_thickness`] (the other dimensions).
        pub fn flange_width(&self) -> T {
            self.flange_width
        }
        /// The flange thickness.
        ///
        /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
        ///
        /// # Usage
        /// Use to read back this checked input of a channel or tee, in the length unit you gave.
        /// It is not a result field: [`Section`] (from `section()`) holds the computed properties.
        ///
        /// # Examples
        /// ```
        /// use ricemath_sections::{Channel, Tee};
        /// assert_eq!(Channel::new(10.0_f64, 4.0, 1.0, 0.5)?.flange_thickness(), 1.0);
        /// assert_eq!(Tee::new(10.0_f32, 4.0, 1.0, 0.5)?.flange_thickness(), 1.0);
        /// # Ok::<(), ricemath_sections::Error>(())
        /// ```
        ///
        /// # See also
        /// [`Self::depth`], [`Self::flange_width`], [`Self::web_thickness`] (the other dimensions).
        pub fn flange_thickness(&self) -> T {
            self.flange_thickness
        }
        /// The web (or stem) thickness.
        ///
        /// Precision (owner decision D45): it returns the stored input in the caller's type `T`; it computes nothing.
        ///
        /// # Usage
        /// Use to read back this checked input of a channel or tee, in the length unit you gave.
        /// It is not a result field: [`Section`] (from `section()`) holds the computed properties.
        ///
        /// # Examples
        /// ```
        /// use ricemath_sections::{Channel, Tee};
        /// assert_eq!(Channel::new(10.0_f64, 4.0, 1.0, 0.5)?.web_thickness(), 0.5);
        /// assert_eq!(Tee::new(10.0_f32, 4.0, 1.0, 0.5)?.web_thickness(), 0.5);
        /// # Ok::<(), ricemath_sections::Error>(())
        /// ```
        ///
        /// # See also
        /// [`Self::depth`], [`Self::flange_width`], [`Self::flange_thickness`] (the other dimensions).
        pub fn web_thickness(&self) -> T {
            self.web_thickness
        }
    };
}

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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for a C shape with sharp corners (web on the left); use [`Tee`] for a flange on a stem.
    /// Lengths in one unit, finite and greater than 0: `depth` (along y), `flange_width` (along x),
    /// `flange_thickness` (under half of `depth`), `web_thickness` (under `flange_width`).
    /// Common mistakes: swapping the two thicknesses, or mixing units (mm and m).
    /// In `f32`, very large or small sizes make `section()` return `OutOfRange`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] when a dimension is NaN, infinite or not greater than 0
    /// (checked in parameter order), when `flange_thickness` is not less than half of `depth`, or when
    /// `web_thickness` is not less than `flange_width`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{Channel, Shape};
    /// let s = Channel::new(10.0_f64, 4.0, 1.0, 1.0)?.section()?;
    /// assert_eq!(s.area, 16.0);
    /// assert_eq!(s.cy, 5.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Tee::new`] (one flange), [`IShape`](crate::IShape) (web in the middle),
    /// [`ZShape`](crate::ZShape) (flanges to opposite sides).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/channel_tee.md#channelnew`.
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

    /// Thin-wall shear-centre x coordinate; y is `depth/2`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    /// Uses flange and web midlines with `b = bf - tw/2`, `h = d - tf`.
    /// Returns `tw/2 - 3 b² tf / (6 b tf + h tw)` in the input length unit.
    /// This is a thin-wall approximation; a thin channel has its centre left of the web.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::channel_tee::Channel;
    /// let c = Channel::new(10.0_f64, 4.0, 0.1, 0.1)?;
    /// assert!(c.shear_centre_x() < 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::warping_constant`], [`Tee::shear_centre_y`].
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channelshear_centre_x`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn shear_centre_x(&self) -> T {
        let b = self.flange_width - self.web_thickness * T::HALF;
        let h = self.depth - self.flange_thickness;
        let bt = b * self.flange_thickness;
        self.web_thickness * T::HALF
            - T::from_f64(3.0) * b * bt / (T::from_f64(6.0) * bt + h * self.web_thickness)
    }

    /// Thin-wall warping constant, in the input length unit to the sixth power.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    /// Uses the same midlines as [`Self::shear_centre_x`]. With `b = bf - tw/2`
    /// and `h = d - tf`, returns `tf b³ h² (3 b tf + 2 h tw) / (12 (6 b tf + h tw))`.
    /// This is the integral of the squared normalized sectorial coordinate times wall thickness.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::channel_tee::Channel;
    /// let c = Channel::new(10.0_f32, 4.0, 0.1, 0.1)?;
    /// assert!(c.warping_constant() > 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::shear_centre_x`].
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channelwarping_constant`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn warping_constant(&self) -> T {
        let b = self.flange_width - self.web_thickness * T::HALF;
        let h = self.depth - self.flange_thickness;
        let bt = b * self.flange_thickness;
        let ht = h * self.web_thickness;
        self.flange_thickness
            * b
            * b
            * b
            * h
            * h
            * ((T::from_f64(3.0) * bt + T::TWO * ht)
                / (T::from_f64(12.0) * (T::from_f64(6.0) * bt + ht)))
    }

    accessors!();
}

impl<T: Float> Shape<T> for Channel<T> {
    /// Area `2 bf tf + tw (d - 2 tf)`; centroid `y = d/2`; all fields from `section_of_rects`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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
    /// Precision (owner decision D45): it checks and stores the inputs in the caller's type `T`; it computes no property.
    ///
    /// # Usage
    /// Use for a flange on top of a central stem; use [`Channel`] for two flanges on a web.
    /// Lengths in one unit, finite and greater than 0: `depth` (total, along y), `flange_width`,
    /// `flange_thickness` (under `depth`), `web_thickness` (the stem, under `flange_width`).
    /// Common mistakes: giving the stem height as `depth` (it includes the flange), or mixed units.
    /// In `f32`, very large or small sizes make `section()` return `OutOfRange`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] when a dimension is NaN, infinite or not greater than 0
    /// (checked in parameter order), when `flange_thickness` is not less than `depth`, or when
    /// `web_thickness` is not less than `flange_width`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::{Shape, Tee};
    /// let s = Tee::new(10.0_f64, 4.0, 1.0, 2.0)?.section()?;
    /// assert_eq!(s.area, 22.0);
    /// assert_eq!(s.cx, 2.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Channel::new`] (two flanges), [`IShape`](crate::IShape) (flanges at top and bottom),
    /// [`Angle`](crate::Angle) (two legs at a corner).
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/channel_tee.md#teenew`.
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

    /// Thin-wall shear-centre y coordinate at the meeting of the midlines.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
    ///
    /// # Usage
    /// Returns `depth - flange_thickness/2`; x is `flange_width/2`.
    /// In this midline model the tee has zero warping constant.
    ///
    /// # Examples
    /// ```
    /// use ricemath_sections::channel_tee::Tee;
    /// let t = Tee::new(10.0_f64, 4.0, 1.0, 0.5)?;
    /// assert_eq!(t.shear_centre_y(), 9.5);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Channel::shear_centre_x`], [`Self::flange_thickness`].
    ///
    /// # References
    ///
    /// textbook; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#teeshear_centre_y`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
    pub fn shear_centre_y(&self) -> T {
        self.depth - self.flange_thickness * T::HALF
    }

    accessors!();
}

impl<T: Float> Shape<T> for Tee<T> {
    /// Area `bf tf + tw (d - tf)`; centroid `x = bf/2`; all fields from `section_of_rects`.
    ///
    /// Precision (owner decision D45): a closed form. It computes in the caller's type `T`, not in f64; each f64 coefficient rounds once to `T`.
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

impl<T: Float> Channel<T> {
    /// A channel with two circular root fillets.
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
    /// use ricemath_sections::channel_tee::Channel;
    /// use ricemath_sections::Shape;
    /// let s = Channel::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?.section()?;
    /// assert!(s.area > 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`Self::new`], [`Shape::section`].
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channelfilleted`. Open gap: derived in src/fillets.rs, not written out here as a full derivation; no source text was read.
    pub fn filleted(
        depth: T,
        flange_width: T,
        flange_thickness: T,
        web_thickness: T,
        root_radius: T,
    ) -> Result<impl Shape<T>, Error> {
        let sharp = Self::new(depth, flange_width, flange_thickness, web_thickness)?;
        crate::fillets::check_radius(
            root_radius,
            flange_width - web_thickness,
            (depth - T::TWO * flange_thickness) / T::TWO,
        )?;
        crate::fillets::add(
            sharp.section()?,
            root_radius,
            &[
                (web_thickness, flange_thickness, T::ONE, T::ONE),
                (web_thickness, depth - flange_thickness, T::ONE, -T::ONE),
            ],
        )
    }
}

impl<T: Float> Tee<T> {
    /// A tee with two circular roots beneath its top flange.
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
    /// use ricemath_sections::channel_tee::Tee;
    /// use ricemath_sections::Shape;
    /// let s = Tee::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.4)?.section()?;
    /// assert!(s.area > 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`Self::new`], [`Shape::section`].
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#teefilleted`. Open gap: derived in src/fillets.rs, not written out here as a full derivation; no source text was read.
    pub fn filleted(
        depth: T,
        flange_width: T,
        flange_thickness: T,
        web_thickness: T,
        root_radius: T,
    ) -> Result<impl Shape<T>, Error> {
        let sharp = Self::new(depth, flange_width, flange_thickness, web_thickness)?;
        crate::fillets::check_radius(
            root_radius,
            (flange_width - web_thickness) / T::TWO,
            depth - flange_thickness,
        )?;
        crate::fillets::add(
            sharp.section()?,
            root_radius,
            &[
                (
                    (flange_width - web_thickness) / T::TWO,
                    depth - flange_thickness,
                    -T::ONE,
                    -T::ONE,
                ),
                (
                    (flange_width + web_thickness) / T::TWO,
                    depth - flange_thickness,
                    T::ONE,
                    -T::ONE,
                ),
            ],
        )
    }
}

impl<T: Float> Channel<T> {
    /// A channel whose flanges thicken linearly from each free edge toward the web.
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
    /// use ricemath_sections::channel_tee::Channel;
    /// use ricemath_sections::Shape;
    /// let s = Channel::tapered(10.0_f64, 6.0, 1.0, 0.5, 0.1)?.section()?;
    /// assert!(s.area > 0.0);
    /// # Ok::<(), ricemath_sections::Error>(())
    /// ```
    /// # See also
    /// [`Self::new`], [`Shape::section`].
    ///
    /// # References
    ///
    /// algorithm; `gere_goodno` (Gere and Goodno, unknown), formula, locator missing, not read (no source text was read). Method: `docs/methods/channel_tee.md#channeltapered`. Open gap: derived in src/tapered.rs, not written out here as a full derivation; no source text was read.
    pub fn tapered(
        depth: T,
        flange_width: T,
        flange_thickness: T,
        web_thickness: T,
        slope: T,
    ) -> Result<impl Shape<T>, Error> {
        let sharp = Self::new(depth, flange_width, flange_thickness, web_thickness)?;
        let r = crate::tapered::root(depth, flange_thickness, flange_width - web_thickness, slope)?;
        let section = if slope == T::ZERO {
            sharp.section()?
        } else {
            let (d, b, t, w, z) = (
                depth,
                flange_width,
                flange_thickness,
                web_thickness,
                T::ZERO,
            );
            crate::polygon::polygon(&[
                [z, z],
                [b, z],
                [b, t],
                [w, r],
                [w, d - r],
                [b, d - t],
                [b, d],
                [z, d],
            ])?
        };
        Ok(crate::tapered::Tapered { section })
    }
}
