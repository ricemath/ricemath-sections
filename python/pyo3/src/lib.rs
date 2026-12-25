// Copyright (c) 2026 Kevin J. Rice
//! Python extension module (pyo3): `Section`, typed errors and the twelve basic shapes.

#[rustfmt::skip]
mod batch;
mod keep;
#[rustfmt::skip]
mod geometry;
#[rustfmt::skip]
mod fem;

use errors::to_py;
use pyo3::prelude::*;
/// Typed exceptions and the mapping from the core error.
#[rustfmt::skip]
pub(crate) mod errors {
    use pyo3::create_exception;
    use pyo3::exceptions::{PyException, PyOSError, PyValueError};
    use pyo3::prelude::*;
    use ricemath_sections::{Error, batch::BatchError};

    create_exception!(pyrmathsections, SectionsError, PyException, "A failed calculation.");
    create_exception!(pyrmathsections, InvalidInputError, SectionsError, "Bad input.");
    create_exception!(pyrmathsections, TooFewVerticesError, SectionsError, "Few points.");
    create_exception!(pyrmathsections, ZeroAreaError, SectionsError, "Zero area.");
    create_exception!(pyrmathsections, OutOfRangeError, SectionsError, "Out of range.");

    create_exception!(pyrmathsections, LengthMismatchError, PyValueError, "A buffer has the wrong length.");
    create_exception!(pyrmathsections, VertexLayoutError, PyValueError, "Coordinates do not divide into lanes.");
    create_exception!(pyrmathsections, LibraryNotFoundError, PyOSError, "The C library was not found (ctypes layer only).");

    /// Set the named fields on a new exception.
    fn with_fields(err: PyErr, argument: &str, numbers: &[(&str, usize)]) -> PyErr {
        let set = Python::attach(|py| -> PyResult<()> {
            let v = err.value(py);
            if !argument.is_empty() {
                v.setattr("argument", argument)?;
            }
            numbers.iter().try_for_each(|(k, n)| v.setattr(*k, *n))
        });
        set.map_or_else(|other| other, |()| err)
    }

    /// Map a batch layout fault to its exception class and fields.
    pub(crate) fn batch_to_py(e: &BatchError) -> PyErr {
        match e {
            BatchError::LengthMismatch { argument, expected, found } => with_fields(
                LengthMismatchError::new_err(format!("{argument}: expected {expected}, found {found}")),
                argument,
                &[("expected", *expected), ("found", *found)],
            ),
            BatchError::VertexLayout { len, polygons } => with_fields(
                VertexLayoutError::new_err(format!("{len} coordinates, {polygons} polygons")),
                "",
                &[("len", *len), ("polygons", *polygons)],
            ),
            _ => SectionsError::new_err("batch fault"),
        }
    }

    /// The `RM_SECTIONS_*` status number of a core error.
    pub(crate) fn status(e: &Error) -> i32 {
        match e {
            Error::InvalidInput { .. } => 1,
            Error::TooFewVertices { .. } => 2,
            Error::ZeroArea => 3,
            Error::OutOfRange { .. } => 4,
            _ => 7,
        }
    }

    /// Constructor of a typed exception from its message.
    type ErrorFactory = fn(String) -> PyErr;

    /// Map a core error to the exception class with its `RM_SECTIONS_*` status and fields.
    pub(crate) fn to_py(e: &Error) -> PyErr {
        let number = status(e);
        let (name, reason, count, label, make): (&str, &str, usize, &str, ErrorFactory) = match e {
            Error::InvalidInput { name, reason } => (name, reason, 0, "invalid_input", InvalidInputError::new_err),
            Error::TooFewVertices { count } => ("", "", *count, "too_few_vertices", TooFewVerticesError::new_err),
            Error::ZeroArea => ("", "", 0, "zero_area", ZeroAreaError::new_err),
            Error::OutOfRange { name } => (name, "", 0, "out_of_range", OutOfRangeError::new_err),
            _ => ("", "", 0, "unknown_error", SectionsError::new_err),
        };
        let err = make(format!("{label}: {name} {reason}").trim().to_owned());
        let set = Python::attach(|py| -> PyResult<()> {
            let v = err.value(py);
            v.setattr("status", number)?;
            v.setattr("status_name", label)?;
            v.setattr("name", name)?;
            v.setattr("reason", reason)?;
            v.setattr("count", count)
        });
        set.map_or_else(|other| other, |()| err)
    }
}

/// Define `Section` and the exact widening from a core section.
macro_rules! section {
    ($($f:ident),*; $($o:ident),*) => {
        /// Geometric properties; a missing closed-form plastic modulus is `None`.
        #[pyclass(frozen, eq, get_all, module = "pyrmathsections._native_pyo3")]
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct Section { $($f: f64,)* $($o: Option<f64>,)* }

        impl Section {
            /// Widen a core section exactly.
            fn from_core<T: Into<f64>>(s: ricemath_sections::Section<T>) -> Self {
                Self { $($f: s.$f.into(),)* $($o: s.$o.map(Into::into),)* }
            }
            /// The 24 values in field order; a missing plastic modulus is NaN.
            fn lane(&self) -> [f64; 24] {
                [$(self.$f,)* $(self.$o.unwrap_or(f64::NAN),)*]
            }
        }

        /// The field names of `Section` in order.
        pub(crate) const FIELDS: [&str; 24] = [$(stringify!($f),)* $(stringify!($o),)*];

        impl Section {
        }
    };
}

section!(
    area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right,
    c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right; zpx, zpy
);

/// Round an input like a C `float` (integers pass unchanged).
trait Narrow {
    /// The f32-side type of the input.
    type Out;
    /// Convert the input.
    fn narrow(self) -> Self::Out;
}

impl Narrow for f64 {
    type Out = f32;
    fn narrow(self) -> f32 {
        <f32 as ricemath_sections::Float>::from_f64(self)
    }
}

impl Narrow for u32 {
    type Out = u32;
    fn narrow(self) -> u32 {
        self
    }
}

/// Define the f64 function and its f32 twin.
macro_rules! shape {
    ($name:ident, $name32:ident, $shape:ident, ($($arg:ident: $ty:ty),*)) => {
        shape!($name, $name32, $shape::new, ($($arg: $ty),*));
    };
    ($name:ident, $name32:ident, $shape:ident::$ctor:ident, ($($arg:ident: $ty:ty),*)) => {
        #[doc = concat!("Section properties of `", stringify!($shape), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $name($($arg: $ty),*) -> PyResult<Section> {
            let shape = $shape::<f64>::$ctor($($arg),*).map_err(|e| to_py(&e))?;
            shape.section().map(Section::from_core).map_err(|e| to_py(&e))
        }
        #[doc = concat!("Section properties of `", stringify!($shape), "` in f32.")]
        #[pyfunction]
        pub(crate) fn $name32($($arg: $ty),*) -> PyResult<Section> {
            let shape = $shape::<f32>::$ctor($(Narrow::narrow($arg)),*).map_err(|e| to_py(&e))?;
            shape.section().map(Section::from_core).map_err(|e| to_py(&e))
        }
    };
}

#[rustfmt::skip]
mod shapes {
    use super::{Narrow, Section, to_py};
    use pyo3::prelude::*;
    use ricemath_sections::{
        Angle, Channel, Circle, CircularSector, CircularSegment, Ellipse, HollowCircle,
        HollowEllipse, HollowRectangle, IShape, Rectangle, RegularPolygon, Semicircle, Shape, Tee,
        Trapezoid, Triangle, ZShape,
    };
    shape!(rectangle, rectangle_f32, Rectangle, (width: f64, height: f64));
    shape!(circle, circle_f32, Circle, (diameter: f64));
    shape!(hollow_circle, hollow_circle_f32, HollowCircle, (diameter: f64, thickness: f64));
    shape!(hollow_rectangle, hollow_rectangle_f32, HollowRectangle, (width: f64, height: f64, thickness: f64));
    shape!(ellipse, ellipse_f32, Ellipse, (width: f64, height: f64));
    shape!(hollow_ellipse, hollow_ellipse_f32, HollowEllipse, (width: f64, height: f64, inner_width: f64, inner_height: f64));
    shape!(triangle, triangle_f32, Triangle, (base: f64, height: f64, apex_offset: f64));
    shape!(trapezoid, trapezoid_f32, Trapezoid, (bottom_width: f64, top_width: f64, height: f64));
    shape!(regular_polygon, regular_polygon_f32, RegularPolygon, (sides: u32, circumradius: f64));
    shape!(circular_sector, circular_sector_f32, CircularSector, (radius: f64, half_angle: f64));
    shape!(circular_segment, circular_segment_f32, CircularSegment, (radius: f64, half_angle: f64));
    shape!(semicircle, semicircle_f32, Semicircle, (diameter: f64));
    shape!(i_shape, i_shape_f32, IShape, (depth: f64, top_width: f64, top_thickness: f64, bottom_width: f64, bottom_thickness: f64, web_thickness: f64));
    shape!(i_shape_symmetric, i_shape_symmetric_f32, IShape::symmetric, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64));
    shape!(i_shape_symmetric_filleted, i_shape_symmetric_filleted_f32, IShape::symmetric_filleted, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64, root_radius: f64));
    shape!(channel_filleted, channel_filleted_f32, Channel::filleted, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64, root_radius: f64));
    shape!(tee_filleted, tee_filleted_f32, Tee::filleted, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64, root_radius: f64));
    shape!(angle_filleted, angle_filleted_f32, Angle::filleted, (leg_x: f64, leg_y: f64, thickness: f64, root_radius: f64));
    shape!(i_shape_symmetric_tapered, i_shape_symmetric_tapered_f32, IShape::symmetric_tapered, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64, slope: f64));
    shape!(channel_tapered, channel_tapered_f32, Channel::tapered, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64, slope: f64));
    shape!(hollow_rectangle_rounded, hollow_rectangle_rounded_f32, HollowRectangle::rounded, (width: f64, height: f64, thickness: f64, outer_radius: f64));
    shape!(channel, channel_f32, Channel, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64));
    shape!(tee, tee_f32, Tee, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64));
    shape!(z_shape, z_shape_f32, ZShape, (depth: f64, flange_width: f64, flange_thickness: f64, web_thickness: f64));
    shape!(angle, angle_f32, Angle, (leg_x: f64, leg_y: f64, thickness: f64));
    shape!(angle_equal, angle_equal_f32, Angle::equal, (leg: f64, thickness: f64));
}

/// The module `pyrmathsections._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
#[rustfmt::skip]
fn native_pyo3(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_sections::VERSION)?;
    m.add("SectionsError", py.get_type::<errors::SectionsError>())?;
    m.add("InvalidInputError", py.get_type::<errors::InvalidInputError>())?;
    m.add("TooFewVerticesError", py.get_type::<errors::TooFewVerticesError>())?;
    m.add("ZeroAreaError", py.get_type::<errors::ZeroAreaError>())?;
    m.add("OutOfRangeError", py.get_type::<errors::OutOfRangeError>())?;
    m.add_class::<Section>()?;
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!(shapes::$f, m)?)?;)* };
    }
    m.add("LengthMismatchError", py.get_type::<errors::LengthMismatchError>())?;
    m.add("VertexLayoutError", py.get_type::<errors::VertexLayoutError>())?;
    m.add("LibraryNotFoundError", py.get_type::<errors::LibraryNotFoundError>())?;
    m.add("SECTION_FIELDS", pyo3::types::PyTuple::new(py, FIELDS)?)?;
    geometry::register(m)?;
    fem::register(m)?;
    batch::register(m)?;
    add!(channel_filleted, channel_filleted_f32, tee_filleted, tee_filleted_f32, angle_filleted, angle_filleted_f32, i_shape_symmetric_tapered, i_shape_symmetric_tapered_f32, channel_tapered, channel_tapered_f32);
    add!(i_shape, i_shape_f32, i_shape_symmetric, i_shape_symmetric_f32, i_shape_symmetric_filleted, i_shape_symmetric_filleted_f32, hollow_rectangle_rounded, hollow_rectangle_rounded_f32, channel, channel_f32, tee, tee_f32, z_shape, z_shape_f32, angle, angle_f32, angle_equal, angle_equal_f32, rectangle,rectangle_f32, circle, circle_f32, hollow_circle, hollow_circle_f32, hollow_rectangle, hollow_rectangle_f32, ellipse, ellipse_f32, hollow_ellipse, hollow_ellipse_f32, triangle, triangle_f32, trapezoid, trapezoid_f32, regular_polygon, regular_polygon_f32, circular_sector, circular_sector_f32, circular_segment, circular_segment_f32, semicircle, semicircle_f32);
    Ok(())
}
