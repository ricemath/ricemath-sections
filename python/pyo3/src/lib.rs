// Copyright (c) 2026 Kevin J. Rice
//! Python extension module (pyo3) over the `ricemath-sections` core crate.

mod errors;
mod shapes;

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
