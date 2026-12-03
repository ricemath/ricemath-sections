// Copyright (c) 2026 Kevin J. Rice
//! Buffer-protocol batch functions over the SIMD batch API of the core crate.

use crate::Section;
use crate::errors::{batch_to_py, status};
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyBufferError;
use pyo3::prelude::*;
use ricemath_sections::batch::{self as cb, BatchError};
use ricemath_sections::{Error, Float};

/// Lane results of a batch.
type Lanes<T> = Vec<Result<ricemath_sections::Section<T>, Error>>;

/// Validate an empty buffer using aligned storage, since its original pointer may be unaligned.
fn empty_buffer<T: Element>(obj: &Bound<'_, PyAny>, error: PyErr) -> PyResult<PyBuffer<T>> {
    let py = obj.py();
    let memoryview = py.import("builtins")?.getattr("memoryview")?;
    let view = memoryview.call1((obj,))?;
    if view.getattr("nbytes")?.extract::<usize>()? != 0 {
        return Err(error);
    }
    if !view.getattr("c_contiguous")?.extract::<bool>()? {
        return Err(PyBufferError::new_err("buffer must be C-contiguous"));
    }
    let format: String = view.getattr("format")?.extract()?;
    let storage = py.import("array")?.getattr("array")?.call1((format, vec![0_i32])).map_err(|_| error)?;
    let mut empty = memoryview.call1((storage,))?.get_item(pyo3::types::PySlice::new(py, 0, 0, 1))?;
    if view.getattr("readonly")?.extract::<bool>()? {
        empty = empty.call_method0("toreadonly")?;
    }
    PyBuffer::<T>::get(&empty)
}

/// Open a C-contiguous buffer of one item format.
fn open<T: Element>(obj: &Bound<'_, PyAny>) -> PyResult<PyBuffer<T>> {
    let buffer = PyBuffer::<T>::get(obj).or_else(|error| empty_buffer(obj, error))?;
    if buffer.is_c_contiguous() {
        Ok(buffer)
    } else {
        Err(PyBufferError::new_err("buffer must be C-contiguous"))
    }
}

/// Open a C-contiguous buffer that can be written.
fn open_mut<T: Element>(obj: &Bound<'_, PyAny>) -> PyResult<PyBuffer<T>> {
    let buffer = open::<T>(obj)?;
    if buffer.readonly() {
        Err(PyBufferError::new_err("buffer must be writable"))
    } else {
        Ok(buffer)
    }
}

/// Fail with `LengthMismatchError` unless the lengths are equal.
fn same(argument: &'static str, expected: usize, found: usize) -> PyResult<()> {
    if expected == found {
        Ok(())
    } else {
        Err(batch_to_py(&BatchError::LengthMismatch { argument, expected, found }))
    }
}

/// Check `out` and `out_status` against the lane count, run, and write every lane.
fn finish<T>(
    py: Python<'_>,
    (out, out_status): (&PyBuffer<f64>, &PyBuffer<i32>),
    lanes: usize,
    run: impl FnOnce() -> Result<Lanes<T>, BatchError> + Send,
) -> PyResult<()>
where
    T: Send + Into<f64>,
{
    let results = py.detach(run).map_err(|e| batch_to_py(&e))?;
    let mut values = vec![f64::NAN; lanes * 24];
    let mut codes = vec![0_i32; lanes];
    for ((slot, code), result) in values.chunks_mut(24).zip(&mut codes).zip(results) {
        match result {
            Ok(section) => slot.copy_from_slice(&Section::from_core(section).lane()),
            Err(error) => *code = status(&error),
        }
    }
    out.copy_from_slice(py, &values)?;
    out_status.copy_from_slice(py, &codes)
}

/// Rectangles in one precision.
fn rectangles<T: Float + Element + Send + Into<f64>>(
    py: Python<'_>,
    [width, height, out, out_status]: [&Bound<'_, PyAny>; 4],
) -> PyResult<()> {
    let (w, h) = (open::<T>(width)?, open::<T>(height)?);
    let (out, out_status) = (open_mut::<f64>(out)?, open_mut::<i32>(out_status)?);
    let lanes = w.item_count();
    same("height", lanes, h.item_count())?;
    same("out", lanes * 24, out.item_count())?;
    same("out_status", lanes, out_status.item_count())?;
    let (w, h) = (w.to_vec(py)?, h.to_vec(py)?);
    finish(py, (&out, &out_status), lanes, move || {
        let mut results = vec![Err(Error::ZeroArea); lanes];
        cb::rectangle_batch(&w, &h, &mut results).map(|()| results)
    })
}

/// Polygons in one precision.
fn polygons<T: Float + Element + Send + Into<f64>>(
    py: Python<'_>,
    [x, y, out, out_status]: [&Bound<'_, PyAny>; 4],
    count: usize,
) -> PyResult<()> {
    let (x, y) = (open::<T>(x)?, open::<T>(y)?);
    let (out, out_status) = (open_mut::<f64>(out)?, open_mut::<i32>(out_status)?);
    same("y", x.item_count(), y.item_count())?;
    same("out", count.saturating_mul(24), out.item_count())?;
    same("out_status", count, out_status.item_count())?;
    let (x, y) = (x.to_vec(py)?, y.to_vec(py)?);
    finish(py, (&out, &out_status), count, move || {
        let mut results = vec![Err(Error::ZeroArea); count];
        cb::polygon_batch(&x, &y, count, &mut results).map(|()| results)
    })
}

/// Rectangle sections for buffers of widths and heights (f64).
#[pyfunction]
fn rectangle_batch(py: Python<'_>, width: &Bound<'_, PyAny>, height: &Bound<'_, PyAny>, out: &Bound<'_, PyAny>, out_status: &Bound<'_, PyAny>) -> PyResult<()> {
    rectangles::<f64>(py, [width, height, out, out_status])
}

/// Rectangle sections for buffers of widths and heights (f32).
#[pyfunction]
fn rectangle_batch_f32(py: Python<'_>, width: &Bound<'_, PyAny>, height: &Bound<'_, PyAny>, out: &Bound<'_, PyAny>, out_status: &Bound<'_, PyAny>) -> PyResult<()> {
    rectangles::<f32>(py, [width, height, out, out_status])
}

/// Polygon sections for vertex-major coordinate buffers (f64).
#[pyfunction]
fn polygon_batch(py: Python<'_>, x: &Bound<'_, PyAny>, y: &Bound<'_, PyAny>, polygons: usize, out: &Bound<'_, PyAny>, out_status: &Bound<'_, PyAny>) -> PyResult<()> {
    self::polygons::<f64>(py, [x, y, out, out_status], polygons)
}

/// Polygon sections for vertex-major coordinate buffers (f32).
#[pyfunction]
fn polygon_batch_f32(py: Python<'_>, x: &Bound<'_, PyAny>, y: &Bound<'_, PyAny>, polygons: usize, out: &Bound<'_, PyAny>, out_status: &Bound<'_, PyAny>) -> PyResult<()> {
    self::polygons::<f32>(py, [x, y, out, out_status], polygons)
}

/// The lane kernel selected for this build.
#[pyfunction]
fn batch_kernel() -> &'static str {
    cb::batch_kernel()
}

/// Add the batch functions to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(rectangle_batch, m)?)?;
    m.add_function(wrap_pyfunction!(rectangle_batch_f32, m)?)?;
    m.add_function(wrap_pyfunction!(polygon_batch, m)?)?;
    m.add_function(wrap_pyfunction!(polygon_batch_f32, m)?)?;
    m.add_function(wrap_pyfunction!(batch_kernel, m)?)
}
