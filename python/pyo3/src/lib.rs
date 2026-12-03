// Copyright (c) 2026 Kevin J. Rice
//! Python extension module (pyo3): `Section`, typed errors and the twelve basic shapes.

use errors::to_py;
use pyo3::prelude::*;
use ricemath_sections::{
    Circle, CircularSector, CircularSegment, Ellipse, HollowCircle, HollowEllipse,
    HollowRectangle, Rectangle, RegularPolygon, Semicircle, Shape, Trapezoid, Triangle,
};

/// Typed exceptions and the mapping from the core error.
pub(crate) mod errors {
    use pyo3::create_exception;
    use pyo3::exceptions::PyException;
    use pyo3::prelude::*;
    use ricemath_sections::Error;

    create_exception!(ricemath_sections_pyo3, SectionsError, PyException, "A failed calculation.");
    create_exception!(ricemath_sections_pyo3, InvalidInputError, SectionsError, "Bad input.");
    create_exception!(ricemath_sections_pyo3, TooFewVerticesError, SectionsError, "Few points.");
    create_exception!(ricemath_sections_pyo3, ZeroAreaError, SectionsError, "Zero area.");
    create_exception!(ricemath_sections_pyo3, OutOfRangeError, SectionsError, "Out of range.");

    /// The `RM_SECTIONS_*` status number and name of a core error.
    fn status(e: &Error) -> (i32, &'static str) {
        match e {
            Error::InvalidInput { .. } => (1, "invalid_input"),
            Error::TooFewVertices { .. } => (2, "too_few_vertices"),
            Error::ZeroArea => (3, "zero_area"),
            Error::OutOfRange { .. } => (4, "out_of_range"),
            _ => (7, "unknown_error"),
        }
    }

    /// Set the attributes of one exception instance.
    fn fill(
        py: Python<'_>,
        err: &PyErr,
        number: i32,
        label: &str,
        name: &str,
        reason: &str,
        count: usize,
    ) -> PyResult<()> {
        let value = err.value(py);
        value.setattr("status", number)?;
        value.setattr("status_name", label)?;
        value.setattr("name", name)?;
        value.setattr("reason", reason)?;
        value.setattr("count", count)
    }

    /// Map a core error to the exception class with its attributes.
    pub(crate) fn to_py(e: &Error) -> PyErr {
        let (number, label) = status(e);
        let (name, reason, count) = match e {
            Error::InvalidInput { name, reason } => (*name, *reason, 0),
            Error::TooFewVertices { count } => ("", "", *count),
            Error::OutOfRange { name } => (*name, "", 0),
            _ => ("", "", 0),
        };
        let message = format!("{label}: {name} {reason}").trim().to_owned();
        let err = match e {
            Error::InvalidInput { .. } => InvalidInputError::new_err(message),
            Error::TooFewVertices { .. } => TooFewVerticesError::new_err(message),
            Error::ZeroArea => ZeroAreaError::new_err(message),
            Error::OutOfRange { .. } => OutOfRangeError::new_err(message),
            _ => SectionsError::new_err(message),
        };
        match Python::attach(|py| fill(py, &err, number, label, name, reason, count)) {
            Ok(()) => err,
            Err(other) => other,
        }
    }
}

/// Define `Section` and the exact widening from a core section.
macro_rules! section {
    ($($f:ident),*; $($o:ident),*) => {
        /// Geometric properties; a missing closed-form plastic modulus is `None`.
        #[pyclass(frozen, eq, get_all, module = "ricemath_sections_pyo3")]
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct Section { $($f: f64,)* $($o: Option<f64>,)* }

        impl Section {
            /// Widen a core section exactly.
            fn from_core<T: Into<f64>>(s: ricemath_sections::Section<T>) -> Self {
                Self { $($f: s.$f.into(),)* $($o: s.$o.map(Into::into),)* }
            }
        }
    };
}

section!(
    area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right,
    c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right; zpx, zpy
);

/// Define the f64 function and its f32 twin (inputs rounded with `as f32`).
macro_rules! shape {
    ($name:ident, $name32:ident, $shape:ident, ($($arg:ident: $ty:ty),*), ($($a32:expr),*)) => {
        #[doc = concat!("Section properties of `", stringify!($shape), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $name($($arg: $ty),*) -> PyResult<Section> {
            let shape = $shape::<f64>::new($($arg),*).map_err(|e| to_py(&e))?;
            shape.section().map(Section::from_core).map_err(|e| to_py(&e))
        }
        #[doc = concat!("Section properties of `", stringify!($shape), "` in f32.")]
        #[pyfunction]
        #[expect(clippy::cast_possible_truncation, reason = "inputs round to f32 like a C float")]
        pub(crate) fn $name32($($arg: $ty),*) -> PyResult<Section> {
            let shape = $shape::<f32>::new($($a32),*).map_err(|e| to_py(&e))?;
            shape.section().map(Section::from_core).map_err(|e| to_py(&e))
        }
    };
}

shape!(rectangle, rectangle_f32, Rectangle, (width: f64, height: f64), (width as f32, height as f32));
shape!(circle, circle_f32, Circle, (diameter: f64), (diameter as f32));
shape!(hollow_circle, hollow_circle_f32, HollowCircle, (diameter: f64, thickness: f64), (diameter as f32, thickness as f32));
shape!(hollow_rectangle, hollow_rectangle_f32, HollowRectangle, (width: f64, height: f64, thickness: f64), (width as f32, height as f32, thickness as f32));
shape!(ellipse, ellipse_f32, Ellipse, (width: f64, height: f64), (width as f32, height as f32));
shape!(hollow_ellipse, hollow_ellipse_f32, HollowEllipse, (width: f64, height: f64, inner_width: f64, inner_height: f64), (width as f32, height as f32, inner_width as f32, inner_height as f32));
shape!(triangle, triangle_f32, Triangle, (base: f64, height: f64, apex_offset: f64), (base as f32, height as f32, apex_offset as f32));
shape!(trapezoid, trapezoid_f32, Trapezoid, (bottom_width: f64, top_width: f64, height: f64), (bottom_width as f32, top_width as f32, height as f32));
shape!(regular_polygon, regular_polygon_f32, RegularPolygon, (sides: u32, circumradius: f64), (sides, circumradius as f32));
shape!(circular_sector, circular_sector_f32, CircularSector, (radius: f64, half_angle: f64), (radius as f32, half_angle as f32));
shape!(circular_segment, circular_segment_f32, CircularSegment, (radius: f64, half_angle: f64), (radius as f32, half_angle as f32));
shape!(semicircle, semicircle_f32, Semicircle, (diameter: f64), (diameter as f32));

/// The module `ricemath_sections_pyo3`.
#[pymodule]
fn ricemath_sections_pyo3(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_sections::VERSION)?;
    m.add("SectionsError", py.get_type::<errors::SectionsError>())?;
    m.add("InvalidInputError", py.get_type::<errors::InvalidInputError>())?;
    m.add("TooFewVerticesError", py.get_type::<errors::TooFewVerticesError>())?;
    m.add("ZeroAreaError", py.get_type::<errors::ZeroAreaError>())?;
    m.add("OutOfRangeError", py.get_type::<errors::OutOfRangeError>())?;
    m.add_class::<Section>()?;
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(rectangle, rectangle_f32, circle, circle_f32, hollow_circle, hollow_circle_f32);
    add!(hollow_rectangle, hollow_rectangle_f32, ellipse, ellipse_f32, hollow_ellipse, hollow_ellipse_f32);
    add!(triangle, triangle_f32, trapezoid, trapezoid_f32, regular_polygon, regular_polygon_f32);
    add!(circular_sector, circular_sector_f32, circular_segment, circular_segment_f32, semicircle, semicircle_f32);
    Ok(())
}
