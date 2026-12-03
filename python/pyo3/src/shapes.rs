// Copyright (c) 2026 Kevin J. Rice
//! The `Section` class and the twelve basic shape functions in both precisions.

use crate::errors::to_py;
use pyo3::prelude::*;
use ricemath_sections::{
    Circle, CircularSector, CircularSegment, Ellipse, HollowCircle, HollowEllipse,
    HollowRectangle, Rectangle, RegularPolygon, Semicircle, Shape, Trapezoid, Triangle,
};

/// Geometric properties; a missing closed-form plastic modulus is `None`.
#[pyclass(frozen, eq, get_all, module = "ricemath_sections_pyo3")]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Section {
    area: f64,
    cx: f64,
    cy: f64,
    ixx: f64,
    iyy: f64,
    ixy: f64,
    polar: f64,
    i1: f64,
    i2: f64,
    theta: f64,
    rx: f64,
    ry: f64,
    r1: f64,
    r2: f64,
    c_left: f64,
    c_right: f64,
    c_bottom: f64,
    c_top: f64,
    zx_bottom: f64,
    zx_top: f64,
    zy_left: f64,
    zy_right: f64,
    zpx: Option<f64>,
    zpy: Option<f64>,
}

impl Section {
    /// Widen a core section exactly.
    fn from_core<T: Into<f64>>(s: ricemath_sections::Section<T>) -> Self {
        Self {
            area: s.area.into(),
            cx: s.cx.into(),
            cy: s.cy.into(),
            ixx: s.ixx.into(),
            iyy: s.iyy.into(),
            ixy: s.ixy.into(),
            polar: s.polar.into(),
            i1: s.i1.into(),
            i2: s.i2.into(),
            theta: s.theta.into(),
            rx: s.rx.into(),
            ry: s.ry.into(),
            r1: s.r1.into(),
            r2: s.r2.into(),
            c_left: s.c_left.into(),
            c_right: s.c_right.into(),
            c_bottom: s.c_bottom.into(),
            c_top: s.c_top.into(),
            zx_bottom: s.zx_bottom.into(),
            zx_top: s.zx_top.into(),
            zy_left: s.zy_left.into(),
            zy_right: s.zy_right.into(),
            zpx: s.zpx.map(Into::into),
            zpy: s.zpy.map(Into::into),
        }
    }
}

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

/// Register the class and the functions.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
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
