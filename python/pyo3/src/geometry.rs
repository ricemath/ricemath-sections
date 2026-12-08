// Copyright (c) 2026 Kevin J. Rice
//! Polygons, composites, torsion constants and moment transforms in both precisions.

use crate::{Narrow, Section, to_py};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ricemath_sections as rs;
use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Composite, Ellipse, Error, Float,
    HollowCircle, HollowEllipse, HollowRectangle, IShape, Rectangle, RegularPolygon, Semicircle,
    Shape, Tee, Trapezoid, Triangle, ZShape,
};

/// Define a frozen record of f64 fields with a constructor.
macro_rules! record {
    ($doc:literal, $name:ident($($f:ident),*)) => {
        #[doc = $doc]
        #[pyclass(frozen, eq, get_all, module = "pyrmathsections._native_pyo3")]
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct $name { $($f: f64),* }

        #[pymethods]
        impl $name {
            #[new]
            fn new($($f: f64),*) -> Self {
                Self { $($f),* }
            }
        }
    };
}

record!("Plastic section moduli and the plastic neutral axis position.", Plastic(zpx, zpy, x_pna, y_pna));
record!("Second moments and product of inertia.", Moments(ixx, iyy, ixy));
record!("Principal second moments and the angle of the first axis.", Principal(i1, i2, theta));

/// One part of a composite; a negative weight is a hole.
#[pyclass(frozen, eq, get_all, module = "pyrmathsections._native_pyo3")]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Part {
    shape: i64,
    params: Vec<f64>,
    dx: f64,
    dy: f64,
    angle: f64,
    weight: f64,
}

#[pymethods]
impl Part {
    #[new]
    #[pyo3(signature = (shape, params, dx=0.0, dy=0.0, angle=0.0, weight=1.0))]
    fn new(shape: &Bound<'_, PyAny>, params: Vec<f64>, dx: f64, dy: f64, angle: f64, weight: f64) -> PyResult<Self> {
        Ok(Self { shape: shape_number(shape)?, params, dx, dy, angle, weight })
    }
}

/// The shape numbers of the C interface.
#[pyclass(eq, eq_int, module = "pyrmathsections._native_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShapeKind {
    #[pyo3(name = "RECTANGLE")] Rectangle = 0,
    #[pyo3(name = "CIRCLE")] Circle = 1,
    #[pyo3(name = "HOLLOW_CIRCLE")] HollowCircle = 2,
    #[pyo3(name = "HOLLOW_RECTANGLE")] HollowRectangle = 3,
    #[pyo3(name = "ELLIPSE")] Ellipse = 4,
    #[pyo3(name = "HOLLOW_ELLIPSE")] HollowEllipse = 5,
    #[pyo3(name = "TRIANGLE")] Triangle = 6,
    #[pyo3(name = "TRAPEZOID")] Trapezoid = 7,
    #[pyo3(name = "REGULAR_POLYGON")] RegularPolygon = 8,
    #[pyo3(name = "CIRCULAR_SECTOR")] CircularSector = 9,
    #[pyo3(name = "CIRCULAR_SEGMENT")] CircularSegment = 10,
    #[pyo3(name = "SEMICIRCLE")] Semicircle = 11,
    #[pyo3(name = "I_SHAPE")] IShape = 12,
    #[pyo3(name = "I_SHAPE_SYMMETRIC")] IShapeSymmetric = 13,
    #[pyo3(name = "CHANNEL")] Channel = 14,
    #[pyo3(name = "TEE")] Tee = 15,
    #[pyo3(name = "ANGLE")] Angle = 16,
    #[pyo3(name = "ANGLE_EQUAL")] AngleEqual = 17,
    #[pyo3(name = "Z_SHAPE")] ZShape = 18,
}

/// A shape number from an int or an int-like enum member.
fn shape_number(obj: &Bound<'_, PyAny>) -> PyResult<i64> {
    match obj.extract::<i64>() {
        Ok(n) => Ok(n),
        Err(_) => obj.call_method0("__int__")?.extract(),
    }
}

/// The side count of a regular polygon from a float parameter.
fn sides<T: Float>(value: T) -> Result<u32, Error> {
    let s = value.to_f64();
    if s.is_finite() && (0.0..=4_294_967_295.0).contains(&s) && s.fract().abs() <= 0.0 {
        // Validated integral values have an exact decimal representation; normalize negative zero.
        s.abs().to_string().parse().map_err(|_| Error::InvalidInput {
            name: "sides", reason: "must be a whole number",
        })
    } else {
        Err(Error::InvalidInput { name: "sides", reason: "must be a whole number" })
    }
}

/// Section of a shape numbered 0 to 11.
fn basic<T: Float>(shape: i64, [a, b, c, d, ..]: [T; 6]) -> Option<Result<Section2<T>, Error>> {
    Some(match shape {
        0 => Rectangle::new(a, b).and_then(|s| s.section()),
        1 => Circle::new(a).and_then(|s| s.section()),
        2 => HollowCircle::new(a, b).and_then(|s| s.section()),
        3 => HollowRectangle::new(a, b, c).and_then(|s| s.section()),
        4 => Ellipse::new(a, b).and_then(|s| s.section()),
        5 => HollowEllipse::new(a, b, c, d).and_then(|s| s.section()),
        6 => Triangle::new(a, b, c).and_then(|s| s.section()),
        7 => Trapezoid::new(a, b, c).and_then(|s| s.section()),
        8 => sides(a).and_then(|n| RegularPolygon::new(n, b)).and_then(|s| s.section()),
        9 => CircularSector::new(a, b).and_then(|s| s.section()),
        10 => CircularSegment::new(a, b).and_then(|s| s.section()),
        11 => Semicircle::new(a).and_then(|s| s.section()),
        _ => return None,
    })
}

/// Core section type.
type Section2<T> = rs::Section<T>;

/// Section of a shape numbered 12 to 18.
fn framed<T: Float>(shape: i64, [a, b, c, d, e, f]: [T; 6]) -> Option<Result<Section2<T>, Error>> {
    Some(match shape {
        12 => IShape::new(a, b, c, d, e, f).and_then(|s| s.section()),
        13 => IShape::symmetric(a, b, c, d).and_then(|s| s.section()),
        14 => Channel::new(a, b, c, d).and_then(|s| s.section()),
        15 => Tee::new(a, b, c, d).and_then(|s| s.section()),
        16 => Angle::new(a, b, c).and_then(|s| s.section()),
        17 => Angle::equal(a, b).and_then(|s| s.section()),
        18 => ZShape::new(a, b, c, d).and_then(|s| s.section()),
        _ => return None,
    })
}

/// Section of a numbered shape, as the C interface builds it.
fn shape_section<T: Float>(shape: i64, p: [T; 6]) -> Result<Section2<T>, Error> {
    basic(shape, p).or_else(|| framed(shape, p)).unwrap_or(Err(Error::InvalidInput {
        name: "shape",
        reason: "is not a shape number",
    }))
}

/// The values of one composite part, read through attributes.
struct PartArgs {
    shape: i64,
    params: [f64; 6],
    numbers: [f64; 4],
}

/// Read a part from any object with the `Part` attributes (this package or the ctypes one).
fn part_args(obj: &Bound<'_, PyAny>) -> PyResult<PartArgs> {
    let number = |name: &str| -> PyResult<f64> { obj.getattr(name)?.extract() };
    let values: Vec<f64> = obj.getattr("params")?.extract()?;
    if values.len() > 6 {
        return Err(PyValueError::new_err("params holds at most 6 values"));
    }
    let mut params = [0.0; 6];
    params.iter_mut().zip(values).for_each(|(slot, value)| *slot = value);
    Ok(PartArgs {
        shape: shape_number(&obj.getattr("shape")?)?,
        params,
        numbers: [number("dx")?, number("dy")?, number("angle")?, number("weight")?],
    })
}

/// Add each part in order; the first error ends the call.
fn composite_of<T: Float>(parts: &[PartArgs], narrow: fn(f64) -> T) -> Result<Section2<T>, Error> {
    let mut sum = Composite::new();
    for p in parts {
        let [dx, dy, angle, weight] = p.numbers.map(narrow);
        sum.add(&shape_section(p.shape, p.params.map(narrow))?, dx, dy, angle, weight)?;
    }
    sum.section()
}

/// Read the parts of a composite.
fn items(parts: &Bound<'_, PyAny>) -> PyResult<Vec<PartArgs>> {
    parts.try_iter()?.map(|item| part_args(&item?)).collect()
}

/// Composite section in f64.
#[pyfunction]
pub(crate) fn composite(parts: &Bound<'_, PyAny>) -> PyResult<Section> {
    composite_of::<f64>(&items(parts)?, |x| x).map(Section::from_core).map_err(|e| to_py(&e))
}

/// Composite section in f32.
#[pyfunction]
pub(crate) fn composite_f32(parts: &Bound<'_, PyAny>) -> PyResult<Section> {
    composite_of::<f32>(&items(parts)?, <f64 as Narrow>::narrow).map(Section::from_core).map_err(|e| to_py(&e))
}

/// Round coordinate pairs like C floats.
fn narrow_pairs(pairs: Vec<[f64; 2]>) -> Vec<[f32; 2]> {
    pairs.into_iter().map(|[x, y]| [x.narrow(), y.narrow()]).collect()
}

/// Polygon section in f64.
#[pyfunction]
pub(crate) fn polygon(vertices: Vec<[f64; 2]>) -> PyResult<Section> {
    rs::polygon(&vertices.into_boxed_slice()).map(Section::from_core).map_err(|e| to_py(&e))
}

/// Polygon section in f32.
#[pyfunction]
pub(crate) fn polygon_f32(vertices: Vec<[f64; 2]>) -> PyResult<Section> {
    rs::polygon(&narrow_pairs(vertices)).map(Section::from_core).map_err(|e| to_py(&e))
}

/// Polygon plastic moduli in f64.
#[pyfunction]
pub(crate) fn polygon_plastic(vertices: Vec<[f64; 2]>) -> PyResult<Plastic> {
    let p = rs::polygon_plastic(&vertices.into_boxed_slice()).map_err(|e| to_py(&e))?;
    Ok(Plastic { zpx: p.zpx, zpy: p.zpy, x_pna: p.x_pna, y_pna: p.y_pna })
}

/// Polygon plastic moduli in f32.
#[pyfunction]
pub(crate) fn polygon_plastic_f32(vertices: Vec<[f64; 2]>) -> PyResult<Plastic> {
    let p = rs::polygon_plastic(&narrow_pairs(vertices)).map_err(|e| to_py(&e))?;
    Ok(Plastic { zpx: p.zpx.into(), zpy: p.zpy.into(), x_pna: p.x_pna.into(), y_pna: p.y_pna.into() })
}

/// Define a torsion function of numbers and its f32 twin.
macro_rules! torsion {
    ($name:ident, $name32:ident, ($($arg:ident),*)) => {
        #[doc = concat!("`", stringify!($name), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $name($($arg: f64),*) -> PyResult<f64> {
            rs::$name($($arg),*).map_err(|e| to_py(&e))
        }
        #[doc = concat!("`", stringify!($name), "` in f32.")]
        #[pyfunction]
        pub(crate) fn $name32($($arg: f64),*) -> PyResult<f64> {
            rs::$name($($arg.narrow()),*).map(f64::from).map_err(|e| to_py(&e))
        }
    };
}

torsion!(torsion_circle, torsion_circle_f32, (diameter));
torsion!(torsion_hollow_circle, torsion_hollow_circle_f32, (diameter, thickness));
torsion!(torsion_ellipse, torsion_ellipse_f32, (width, height));
torsion!(torsion_equilateral_triangle, torsion_equilateral_triangle_f32, (side));
torsion!(torsion_rectangle, torsion_rectangle_f32, (width, height));

/// Closed thin-wall torsion constant in f64.
#[pyfunction]
pub(crate) fn torsion_thin_wall_closed(enclosed_area: f64, segments: Vec<[f64; 2]>) -> PyResult<f64> {
    rs::torsion_thin_wall_closed(enclosed_area, &segments.into_boxed_slice()).map_err(|e| to_py(&e))
}

/// Closed thin-wall torsion constant in f32.
#[pyfunction]
pub(crate) fn torsion_thin_wall_closed_f32(enclosed_area: f64, segments: Vec<[f64; 2]>) -> PyResult<f64> {
    rs::torsion_thin_wall_closed(enclosed_area.narrow(), &narrow_pairs(segments))
        .map(f64::from)
        .map_err(|e| to_py(&e))
}

/// Open thin-wall torsion constant in f64.
#[pyfunction]
pub(crate) fn torsion_thin_wall_open_approx(segments: Vec<[f64; 2]>) -> PyResult<f64> {
    rs::torsion_thin_wall_open_approx(&segments.into_boxed_slice()).map_err(|e| to_py(&e))
}

/// Open thin-wall torsion constant in f32.
#[pyfunction]
pub(crate) fn torsion_thin_wall_open_approx_f32(segments: Vec<[f64; 2]>) -> PyResult<f64> {
    rs::torsion_thin_wall_open_approx(&narrow_pairs(segments)).map(f64::from).map_err(|e| to_py(&e))
}

/// Read moments from any object with `ixx`, `iyy` and `ixy`.
fn moments_of(obj: &Bound<'_, PyAny>) -> PyResult<rs::Moments<f64>> {
    Ok(rs::Moments { ixx: obj.getattr("ixx")?.extract()?, iyy: obj.getattr("iyy")?.extract()?, ixy: obj.getattr("ixy")?.extract()? })
}

/// Round moments like C floats.
fn moments_f32(obj: &Bound<'_, PyAny>) -> PyResult<rs::Moments<f32>> {
    let m = moments_of(obj)?;
    Ok(rs::Moments { ixx: m.ixx.narrow(), iyy: m.iyy.narrow(), ixy: m.ixy.narrow() })
}

/// Widen core moments exactly.
fn widen<T: Into<f64>>(m: rs::Moments<T>) -> Moments {
    Moments { ixx: m.ixx.into(), iyy: m.iyy.into(), ixy: m.ixy.into() }
}

/// Widen core principal moments exactly.
fn widen_principal<T: Into<f64>>(p: rs::Principal<T>) -> Principal {
    Principal { i1: p.i1.into(), i2: p.i2.into(), theta: p.theta.into() }
}

/// Parallel-axis shift in f64.
#[pyfunction]
pub(crate) fn shift(moments: &Bound<'_, PyAny>, area: f64, dx: f64, dy: f64) -> PyResult<Moments> {
    Ok(widen(rs::shift(moments_of(moments)?, area, dx, dy)))
}

/// Parallel-axis shift in f32.
#[pyfunction]
pub(crate) fn shift_f32(moments: &Bound<'_, PyAny>, area: f64, dx: f64, dy: f64) -> PyResult<Moments> {
    Ok(widen(rs::shift(moments_f32(moments)?, area.narrow(), dx.narrow(), dy.narrow())))
}

/// Rotation of the axes in f64.
#[pyfunction]
pub(crate) fn rotate(moments: &Bound<'_, PyAny>, angle: f64) -> PyResult<Moments> {
    Ok(widen(rs::rotate(moments_of(moments)?, angle)))
}

/// Rotation of the axes in f32.
#[pyfunction]
pub(crate) fn rotate_f32(moments: &Bound<'_, PyAny>, angle: f64) -> PyResult<Moments> {
    Ok(widen(rs::rotate(moments_f32(moments)?, angle.narrow())))
}

/// Principal moments in f64.
#[pyfunction]
pub(crate) fn principal(moments: &Bound<'_, PyAny>) -> PyResult<Principal> {
    Ok(widen_principal(rs::principal(moments_of(moments)?)))
}

/// Principal moments in f32.
#[pyfunction]
pub(crate) fn principal_f32(moments: &Bound<'_, PyAny>) -> PyResult<Principal> {
    Ok(widen_principal(rs::principal(moments_f32(moments)?)))
}

/// Add the classes and functions of this module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Plastic>()?;
    m.add_class::<Part>()?;
    m.add_class::<Moments>()?;
    m.add_class::<Principal>()?;
    m.add_class::<ShapeKind>()?;
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(
        composite, composite_f32, polygon, polygon_f32, polygon_plastic, polygon_plastic_f32,
        torsion_circle, torsion_circle_f32, torsion_hollow_circle, torsion_hollow_circle_f32,
        torsion_ellipse, torsion_ellipse_f32, torsion_equilateral_triangle,
        torsion_equilateral_triangle_f32, torsion_rectangle, torsion_rectangle_f32,
        torsion_thin_wall_closed, torsion_thin_wall_closed_f32, torsion_thin_wall_open_approx,
        torsion_thin_wall_open_approx_f32, shift, shift_f32, rotate, rotate_f32, principal,
        principal_f32
    );
    Ok(())
}
