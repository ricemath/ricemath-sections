// Copyright (c) 2026 Kevin J. Rice
//! Python extension module (pyo3) over the `ricemath-sections` core crate.

mod shapes;

/// Typed exceptions and the mapping from the core error.
pub(crate) mod errors {
    use pyo3::create_exception;
    use pyo3::exceptions::PyException;
    use pyo3::prelude::*;
    use ricemath_sections::Error;

    create_exception!(ricemath_sections_pyo3, SectionsError, PyException, "A failed calculation.");
    create_exception!(
        ricemath_sections_pyo3,
        InvalidInputError,
        SectionsError,
        "An input is invalid."
    );
    create_exception!(
        ricemath_sections_pyo3,
        TooFewVerticesError,
        SectionsError,
        "Fewer than three vertices."
    );
    create_exception!(ricemath_sections_pyo3, ZeroAreaError, SectionsError, "The area is zero.");
    create_exception!(
        ricemath_sections_pyo3,
        OutOfRangeError,
        SectionsError,
        "A result is out of range."
    );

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

use pyo3::prelude::*;

/// The module `ricemath_sections_pyo3`.
#[pymodule]
fn ricemath_sections_pyo3(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_sections::VERSION)?;
    m.add("SectionsError", py.get_type::<errors::SectionsError>())?;
    m.add("InvalidInputError", py.get_type::<errors::InvalidInputError>())?;
    m.add("TooFewVerticesError", py.get_type::<errors::TooFewVerticesError>())?;
    m.add("ZeroAreaError", py.get_type::<errors::ZeroAreaError>())?;
    m.add("OutOfRangeError", py.get_type::<errors::OutOfRangeError>())?;
    shapes::register(m)
}
