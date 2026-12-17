// Copyright (c) 2026 Kevin J. Rice
//! Finite-element torsion constant, warping constant, shear centre and shear areas.

use crate::{Narrow, to_py};
use pyo3::prelude::*;
use ricemath_sections::fem;

/// Shear areas `asy`, `asz` and the coefficients `ky = asy / area`, `kz = asz / area`.
#[pyclass(frozen, eq, get_all, module = "pyrmathsections._native_pyo3")]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShearAreas {
    asy: f64,
    asz: f64,
    ky: f64,
    kz: f64,
}

#[pymethods]
impl ShearAreas {
    #[new]
    fn new(asy: f64, asz: f64, ky: f64, kz: f64) -> Self {
        Self { asy, asz, ky, kz }
    }
}

impl ShearAreas {
    /// Widen the core result exactly.
    fn from_core<T: Into<f64>>(s: fem::ShearAreas<T>) -> Self {
        Self { asy: s.asy.into(), asz: s.asz.into(), ky: s.ky.into(), kz: s.kz.into() }
    }
}

/// Round coordinate pairs like C floats.
fn narrow_nodes(nodes: Vec<[f64; 2]>) -> Vec<[f32; 2]> {
    nodes.into_iter().map(|[x, y]| [x.narrow(), y.narrow()]).collect()
}

/// Define a scalar FEM function and its f32 twin.
macro_rules! scalar {
    ($name:ident, $name32:ident, $core:ident) => {
        #[doc = concat!("`", stringify!($core), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $name(nodes: Vec<[f64; 2]>, triangles: Vec<[usize; 3]>) -> PyResult<f64> {
            let mut work = vec![0.0_f64; fem::fem_work_len(nodes.len())];
            fem::$core(&nodes.into_boxed_slice(), &triangles.into_boxed_slice(), &mut work).map_err(|e| to_py(&e))
        }
        #[doc = concat!("`", stringify!($core), "` in f32.")]
        #[pyfunction]
        pub(crate) fn $name32(nodes: Vec<[f64; 2]>, triangles: Vec<[usize; 3]>) -> PyResult<f64> {
            let mut work = vec![0.0_f32; fem::fem_work_len(nodes.len())];
            fem::$core(&narrow_nodes(nodes), &triangles.into_boxed_slice(), &mut work)
                .map(f64::from)
                .map_err(|e| to_py(&e))
        }
    };
}

/// Define a shear-area FEM function and its f32 twin.
macro_rules! shear {
    ($name:ident, $name32:ident, $core:ident) => {
        #[doc = concat!("`", stringify!($core), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $name(
            nodes: Vec<[f64; 2]>,
            triangles: Vec<[usize; 3]>,
            poisson_ratio: f64,
        ) -> PyResult<ShearAreas> {
            let mut work = vec![0.0_f64; fem::shear_work_len(nodes.len())];
            fem::$core(&nodes.into_boxed_slice(), &triangles.into_boxed_slice(), poisson_ratio, &mut work)
                .map(ShearAreas::from_core)
                .map_err(|e| to_py(&e))
        }
        #[doc = concat!("`", stringify!($core), "` in f32.")]
        #[pyfunction]
        pub(crate) fn $name32(
            nodes: Vec<[f64; 2]>,
            triangles: Vec<[usize; 3]>,
            poisson_ratio: f64,
        ) -> PyResult<ShearAreas> {
            let mut work = vec![0.0_f32; fem::shear_work_len(nodes.len())];
            fem::$core(&narrow_nodes(nodes), &triangles.into_boxed_slice(), poisson_ratio.narrow(), &mut work)
                .map(ShearAreas::from_core)
                .map_err(|e| to_py(&e))
        }
    };
}

scalar!(torsion_constant_fem, torsion_constant_fem_f32, torsion_constant_fem);
scalar!(warping_constant_fem, warping_constant_fem_f32, warping_constant_fem);
shear!(shear_areas_pilkey, shear_areas_pilkey_f32, shear_areas_pilkey);
shear!(shear_areas_cowper, shear_areas_cowper_f32, shear_areas_cowper);

/// `shear_centre_trefftz` in f64.
#[pyfunction]
pub(crate) fn shear_centre_trefftz(nodes: Vec<[f64; 2]>, triangles: Vec<[usize; 3]>) -> PyResult<(f64, f64)> {
    let mut work = vec![0.0_f64; fem::fem_work_len(nodes.len())];
    let [x, y] = fem::shear_centre_trefftz(&nodes.into_boxed_slice(), &triangles.into_boxed_slice(), &mut work).map_err(|e| to_py(&e))?;
    Ok((x, y))
}

/// `shear_centre_trefftz` in f32.
#[pyfunction]
pub(crate) fn shear_centre_trefftz_f32(nodes: Vec<[f64; 2]>, triangles: Vec<[usize; 3]>) -> PyResult<(f64, f64)> {
    let mut work = vec![0.0_f32; fem::fem_work_len(nodes.len())];
    let [x, y] = fem::shear_centre_trefftz(&narrow_nodes(nodes), &triangles.into_boxed_slice(), &mut work)
        .map_err(|e| to_py(&e))?;
    Ok((x.into(), y.into()))
}

/// Add the FEM class and functions to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<ShearAreas>()?;
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(
        torsion_constant_fem, torsion_constant_fem_f32, warping_constant_fem, warping_constant_fem_f32,
        shear_centre_trefftz, shear_centre_trefftz_f32, shear_areas_pilkey, shear_areas_pilkey_f32,
        shear_areas_cowper, shear_areas_cowper_f32
    );
    Ok(())
}
