//! Thin WebAssembly calls for every public section function.
//!
//! One instance per thread. A panic is a trap. The module imports nothing.
//! Argument lists are `f64`; the `f32` call rounds each float argument to `f32`.

use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_sections::transform::{Moments, Principal};
use ricemath_sections::{
    Error, Float, Section, Shape, angle_z, basic, channel_tee, circular, composite, fem,
    hollow_box_ellipse, i_shape, plastic, polygon, segment, straight, torsion, transform,
};
use ricemath_sections_capi::{
    error_status, rm_sections_status_name, rm_sections_version, section_to_c,
};

/// Status when the argument list does not match the function.
pub const RM_SECTIONS_WASM_BAD_CALL: i32 = 100;

/// Error details for the calling thread. Start with all fields zero, then set `status`.
/// `InvalidInput` fills `name` and `reason`; `TooFewVertices` fills `count`;
/// `OutOfRange` fills `name`. Texts are cut at 27 or 79 bytes, then a zero byte.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsError {
    /// Vertex count for `TooFewVertices`.
    pub count: u64,
    /// Status code.
    pub status: i32,
    /// Zero-terminated input or result name.
    pub name: [c_char; 28],
    /// Zero-terminated explanation.
    pub reason: [c_char; 80],
}

const MAX_VALUES: usize = 16_777_216;
const ARITY: [usize; 19] = [2, 1, 2, 3, 2, 4, 3, 3, 2, 2, 2, 1, 6, 4, 4, 4, 3, 2, 4];
const EMPTY: RmSectionsError = RmSectionsError {
    count: 0,
    status: 0,
    name: [0; 28],
    reason: [0; 80],
};

fn text<const N: usize>(out: &mut [c_char; N], value: &str) {
    for (dst, src) in out.iter_mut().take(N.saturating_sub(1)).zip(value.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
}

/// Converts a core error to the C record without changing the calling-thread record.
#[must_use]
pub fn error_record(e: &Error) -> RmSectionsError {
    let mut r = RmSectionsError {
        status: error_status(e),
        ..EMPTY
    };
    match e {
        Error::InvalidInput { name, reason } => {
            text(&mut r.name, name);
            text(&mut r.reason, reason);
        }
        Error::TooFewVertices { count } => r.count = *count as u64,
        Error::OutOfRange { name } => text(&mut r.name, name),
        _ => {}
    }
    r
}

/// Names of function numbers 0 to 43, in call order.
pub const FUNCTION_NAMES: [&CStr; 44] = [
    c"rectangle",
    c"circle",
    c"hollow_circle",
    c"hollow_rectangle",
    c"ellipse",
    c"hollow_ellipse",
    c"triangle",
    c"trapezoid",
    c"regular_polygon",
    c"circular_sector",
    c"circular_segment",
    c"semicircle",
    c"i_shape",
    c"i_shape_symmetric",
    c"channel",
    c"tee",
    c"angle",
    c"angle_equal",
    c"z_shape",
    c"polygon",
    c"composite",
    c"torsion_circle",
    c"torsion_hollow_circle",
    c"torsion_ellipse",
    c"torsion_equilateral_triangle",
    c"torsion_rectangle",
    c"torsion_thin_wall_closed",
    c"torsion_thin_wall_open_approx",
    c"polygon_plastic",
    c"shift",
    c"rotate",
    c"principal",
    c"fem_torsion_constant",
    c"fem_warping_constant",
    c"fem_shear_centre",
    c"fem_shear_areas_pilkey",
    c"fem_shear_areas_cowper",
    c"i_shape_symmetric_filleted",
    c"hollow_rectangle_rounded",
    c"channel_filleted",
    c"tee_filleted",
    c"angle_filleted",
    c"i_shape_symmetric_tapered",
    c"channel_tapered",
];

/// A rejected call, or a core error.
#[derive(Debug)]
pub enum Fault {
    /// The function number or the argument list is not valid for a call.
    BadCall(&'static str),
    /// The core returned an error.
    Core(Error),
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    error: RmSectionsError,
}

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), error: EMPTY })
    };
}

fn whole_u32(value: f64) -> Option<u32> {
    if !value.is_finite() || !(0.0..=4_294_967_295.0).contains(&value) {
        return None;
    }
    if value == 0.0 {
        return Some(0);
    }
    // Decode the binary significand. In this range a whole number has exponent 0..=31.
    let bits = value.to_bits();
    let exponent = u32::try_from((bits >> 52) & 0x7ff)
        .ok()?
        .checked_sub(1023)?;
    let shift = 52_u32.checked_sub(exponent)?;
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    let integer = significand.checked_shr(shift)?;
    if integer.checked_shl(shift)? != significand {
        return None;
    }
    u32::try_from(integer).ok()
}

fn at<T: Float>(args: &[f64], index: usize) -> Result<T, Fault> {
    args.get(index)
        .copied()
        .map(T::from_f64)
        .ok_or(Fault::BadCall("wrong argument count"))
}

fn need(args: &[f64], count: usize) -> Result<(), Fault> {
    if args.len() == count {
        Ok(())
    } else {
        Err(Fault::BadCall("wrong argument count"))
    }
}

fn pairs<T: Float>(args: &[f64]) -> Result<Vec<[T; 2]>, Fault> {
    if args.len() % 2 != 0 {
        return Err(Fault::BadCall("odd pair list"));
    }
    args.chunks_exact(2)
        .map(|pair| match pair {
            [x, y] => Ok([T::from_f64(*x), T::from_f64(*y)]),
            _ => Err(Fault::BadCall("odd pair list")),
        })
        .collect()
}

fn built<T: Float>(made: Result<impl Shape<T>, Error>) -> Result<Section<T>, Fault> {
    made.map_err(Fault::Core)?.section().map_err(Fault::Core)
}

/// Root-filleted and tapered shapes (codes 39 to 43).
fn formed_shape<T: Float>(shape: u32, dims: &[f64]) -> Result<Section<T>, Fault> {
    let x = |i: usize| at(dims, i);
    match shape {
        39 => built(channel_tee::Channel::filleted(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
            x(4)?,
        )),
        40 => built(channel_tee::Tee::filleted(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
            x(4)?,
        )),
        41 => built(angle_z::Angle::filleted(x(0)?, x(1)?, x(2)?, x(3)?)),
        42 => built(i_shape::IShape::symmetric_tapered(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
            x(4)?,
        )),
        43 => built(channel_tee::Channel::tapered(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
            x(4)?,
        )),
        _ => Err(Fault::BadCall("bad shape")),
    }
}

fn shape_of<T: Float>(shape: u32, dims: &[f64]) -> Result<Section<T>, Fault> {
    let x = |i: usize| at(dims, i);
    match shape {
        0 => built(basic::Rectangle::new(x(0)?, x(1)?)),
        1 => built(basic::Circle::new(x(0)?)),
        2 => built(basic::HollowCircle::new(x(0)?, x(1)?)),
        3 => built(hollow_box_ellipse::HollowRectangle::new(
            x(0)?,
            x(1)?,
            x(2)?,
        )),
        4 => built(hollow_box_ellipse::Ellipse::new(x(0)?, x(1)?)),
        5 => built(hollow_box_ellipse::HollowEllipse::new(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
        )),
        6 => built(straight::Triangle::new(x(0)?, x(1)?, x(2)?)),
        7 => built(straight::Trapezoid::new(x(0)?, x(1)?, x(2)?)),
        8 => {
            let sides = whole_u32(*dims.first().ok_or(Fault::BadCall("wrong argument count"))?)
                .ok_or(Fault::BadCall("bad sides"))?;
            built(straight::RegularPolygon::new(sides, x(1)?))
        }
        9 => built(circular::CircularSector::new(x(0)?, x(1)?)),
        10 => built(segment::CircularSegment::new(x(0)?, x(1)?)),
        11 => built(circular::Semicircle::new(x(0)?)),
        12 => built(i_shape::IShape::new(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
            x(4)?,
            x(5)?,
        )),
        13 => built(i_shape::IShape::symmetric(x(0)?, x(1)?, x(2)?, x(3)?)),
        14 => built(channel_tee::Channel::new(x(0)?, x(1)?, x(2)?, x(3)?)),
        15 => built(channel_tee::Tee::new(x(0)?, x(1)?, x(2)?, x(3)?)),
        16 => built(angle_z::Angle::new(x(0)?, x(1)?, x(2)?)),
        17 => built(angle_z::Angle::equal(x(0)?, x(1)?)),
        18 => built(angle_z::ZShape::new(x(0)?, x(1)?, x(2)?, x(3)?)),
        37 => built(i_shape::IShape::symmetric_filleted(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
            x(4)?,
        )),
        38 => built(hollow_box_ellipse::HollowRectangle::rounded(
            x(0)?,
            x(1)?,
            x(2)?,
            x(3)?,
        )),
        39..=43 => formed_shape(shape, dims),
        _ => Err(Fault::BadCall("bad shape")),
    }
}

fn section_values<T: Float>(section: &Section<T>) -> Vec<f64> {
    let c = section_to_c(section);
    [
        c.area,
        c.cx,
        c.cy,
        c.ixx,
        c.iyy,
        c.ixy,
        c.polar,
        c.i1,
        c.i2,
        c.theta,
        c.rx,
        c.ry,
        c.r1,
        c.r2,
        c.c_left,
        c.c_right,
        c.c_bottom,
        c.c_top,
        c.zx_bottom,
        c.zx_top,
        c.zy_left,
        c.zy_right,
        c.zpx,
        c.zpy,
    ]
    .into_iter()
    .map(Float::to_f64)
    .collect()
}

fn polygon_of<T: Float>(args: &[f64]) -> Result<Section<T>, Fault> {
    polygon(&pairs(args)?).map_err(Fault::Core)
}

fn composite_of<T: Float>(args: &[f64]) -> Result<Section<T>, Fault> {
    if args.len() % 11 != 0 {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let mut acc = composite::Composite::new();
    for part in args.chunks(11) {
        let shape = whole_u32(*part.first().ok_or(Fault::BadCall("wrong argument count"))?)
            .filter(|n| *n <= 18)
            .ok_or(Fault::BadCall("bad shape"))?;
        acc.add(
            &shape_of::<T>(
                shape,
                part.get(1..7)
                    .ok_or(Fault::BadCall("wrong argument count"))?,
            )?,
            at(part, 7)?,
            at(part, 8)?,
            at(part, 9)?,
            at(part, 10)?,
        )
        .map_err(Fault::Core)?;
    }
    acc.section().map_err(Fault::Core)
}

fn thin_closed<T: Float>(args: &[f64]) -> Result<T, Fault> {
    if args.is_empty() {
        return Err(Fault::BadCall("wrong argument count"));
    }
    if args.len() % 2 == 0 {
        return Err(Fault::BadCall("odd pair list"));
    }
    torsion::torsion_thin_wall_closed(
        at(args, 0)?,
        &pairs(
            args.get(1..)
                .ok_or(Fault::BadCall("wrong argument count"))?,
        )?,
    )
    .map_err(Fault::Core)
}

fn thin_open<T: Float>(args: &[f64]) -> Result<T, Fault> {
    torsion::torsion_thin_wall_open_approx(&pairs(args)?).map_err(Fault::Core)
}

fn torsion_of<T: Float>(function: u32, args: &[f64]) -> Result<T, Fault> {
    match function {
        21 => {
            need(args, 1)?;
            torsion::torsion_circle(at(args, 0)?).map_err(Fault::Core)
        }
        22 => {
            need(args, 2)?;
            torsion::torsion_hollow_circle(at(args, 0)?, at(args, 1)?).map_err(Fault::Core)
        }
        23 => {
            need(args, 2)?;
            torsion::torsion_ellipse(at(args, 0)?, at(args, 1)?).map_err(Fault::Core)
        }
        24 => {
            need(args, 1)?;
            torsion::torsion_equilateral_triangle(at(args, 0)?).map_err(Fault::Core)
        }
        25 => {
            need(args, 2)?;
            torsion::torsion_rectangle(at(args, 0)?, at(args, 1)?).map_err(Fault::Core)
        }
        26 => thin_closed(args),
        27 => thin_open(args),
        _ => Err(Fault::BadCall("unknown function")),
    }
}

type Mesh<T> = (Vec<[T; 2]>, Vec<[usize; 3]>);

/// Reads `node_count, x0, y0, ..., i0, j0, k0, ...` into nodes and triangles.
fn mesh_of<T: Float>(args: &[f64]) -> Result<Mesh<T>, Fault> {
    let count = whole_u32(*args.first().ok_or(Fault::BadCall("wrong argument count"))?)
        .ok_or(Fault::BadCall("bad node count"))? as usize;
    let rest = args
        .get(1..)
        .ok_or(Fault::BadCall("wrong argument count"))?;
    let split = count
        .checked_mul(2)
        .filter(|n| *n <= rest.len())
        .ok_or(Fault::BadCall("wrong argument count"))?;
    let (node_values, index_values) = rest.split_at(split);
    if index_values.len() % 3 != 0 {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let triangles = index_values
        .chunks_exact(3)
        .map(|t| {
            let index = |i: usize| {
                t.get(i)
                    .copied()
                    .and_then(whole_u32)
                    .map(|v| v as usize)
                    .ok_or(Fault::BadCall("bad node index"))
            };
            Ok([index(0)?, index(1)?, index(2)?])
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    Ok((pairs(node_values)?, triangles))
}

fn fem_of<T: Float>(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let shear = function >= 35;
    let (nu, mesh_args) = if shear {
        (
            at::<T>(args, 0)?,
            args.get(1..)
                .ok_or(Fault::BadCall("wrong argument count"))?,
        )
    } else {
        (T::from_f64(0.0), args)
    };
    let (nodes, triangles) = mesh_of::<T>(mesh_args)?;
    let mut work = vec![T::from_f64(0.0); fem::shear_work_len(nodes.len())];
    let values = match function {
        32 => vec![fem::torsion_constant_fem(&nodes, &triangles, &mut work).map_err(Fault::Core)?],
        33 => vec![fem::warping_constant_fem(&nodes, &triangles, &mut work).map_err(Fault::Core)?],
        34 => fem::shear_centre_trefftz(&nodes, &triangles, &mut work)
            .map_err(Fault::Core)?
            .to_vec(),
        _ => {
            let s = if function == 35 {
                fem::shear_areas_pilkey(&nodes, &triangles, nu, &mut work)
            } else {
                fem::shear_areas_cowper(&nodes, &triangles, nu, &mut work)
            }
            .map_err(Fault::Core)?;
            vec![s.asy, s.asz, s.ky, s.kz]
        }
    };
    Ok(values.into_iter().map(Float::to_f64).collect())
}

fn moments<T: Float>(args: &[f64]) -> Result<Moments<T>, Fault> {
    Ok(Moments {
        ixx: at(args, 0)?,
        iyy: at(args, 1)?,
        ixy: at(args, 2)?,
    })
}

fn moment_values<T: Float>(m: Moments<T>) -> Vec<f64> {
    [m.ixx, m.iyy, m.ixy]
        .into_iter()
        .map(Float::to_f64)
        .collect()
}

fn dispatch<T: Float>(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    match function {
        0..=18 => {
            if args.len()
                != *ARITY
                    .get(function as usize)
                    .ok_or(Fault::BadCall("unknown function"))?
            {
                return Err(Fault::BadCall("wrong argument count"));
            }
            Ok(section_values(&shape_of::<T>(function, args)?))
        }
        37..=43 => {
            let arity = if matches!(function, 38 | 41) { 4 } else { 5 };
            if args.len() != arity {
                return Err(Fault::BadCall("wrong argument count"));
            }
            Ok(section_values(&shape_of::<T>(function, args)?))
        }
        19 => Ok(section_values(&polygon_of::<T>(args)?)),
        20 => Ok(section_values(&composite_of::<T>(args)?)),
        21..=27 => Ok(vec![torsion_of::<T>(function, args)?.to_f64()]),
        28 => {
            let p: ricemath_sections::Plastic<T> =
                plastic::polygon_plastic(&pairs(args)?).map_err(Fault::Core)?;
            Ok([p.zpx, p.zpy, p.x_pna, p.y_pna]
                .into_iter()
                .map(Float::to_f64)
                .collect())
        }
        29 => {
            need(args, 6)?;
            Ok(moment_values(transform::shift(
                moments::<T>(args)?,
                at(args, 3)?,
                at(args, 4)?,
                at(args, 5)?,
            )))
        }
        30 => {
            need(args, 4)?;
            Ok(moment_values(transform::rotate(
                moments::<T>(args)?,
                at(args, 3)?,
            )))
        }
        31 => {
            need(args, 3)?;
            let p: Principal<T> = transform::principal(moments(args)?);
            Ok([p.i1, p.i2, p.theta]
                .into_iter()
                .map(Float::to_f64)
                .collect())
        }
        32..=36 => fem_of::<T>(function, args),
        _ => Err(Fault::BadCall("unknown function")),
    }
}

/// Runs one function and replaces `out` with the flat result.
///
/// Float arguments are `T::from_f64`. No formula lives here: each arm calls the core
/// item by its module path, in the argument order of that item's fixture closure.
/// On failure `out` is left unchanged.
///
/// # Errors
/// Returns [`Fault::BadCall`] for an invalid function or argument list, or
/// [`Fault::Core`] when the core geometry function rejects the inputs or result.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("list above 16777216 values"));
    }
    let values = dispatch::<T>(function, args)?;
    out.clear();
    out.extend(values);
    Ok(())
}

fn bad_call_record(text: &str) -> RmSectionsError {
    let mut error = RmSectionsError {
        status: RM_SECTIONS_WASM_BAD_CALL,
        ..EMPTY
    };
    for (dst, src) in error.reason.iter_mut().take(79).zip(text.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
    error
}

fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.args.clear();
        state.args.resize(count as usize, 0.0);
        state.args.as_mut_ptr()
    })
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let state = &mut *cell.borrow_mut();
        match call::<T>(function, &state.args, &mut state.result) {
            Ok(()) => {
                state.error = EMPTY;
                0
            }
            Err(fault) => {
                state.result.clear();
                state.error = match fault {
                    Fault::Core(error) => error_record(&error),
                    Fault::BadCall(text) => bad_call_record(text),
                };
                state.error.status
            }
        }
    })
}

fn addr(ptr: *const u8) -> u32 {
    // The wasm ABI uses 32-bit addresses; native tests retain the same low 32 bits.
    u32::try_from(ptr as usize & u32::MAX as usize).unwrap_or(0)
}

fn status_name_ptr(status: i32) -> *const c_char {
    if status == RM_SECTIONS_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        rm_sections_status_name(status)
    }
}

fn version_ptr() -> *const c_char {
    rm_sections_version()
}

/// Argument buffer for this thread: `count` zeros. The host writes `f64` values here.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_args(count: u32) -> u32 {
    addr(args_ptr(count).cast())
}

/// Runs function `function` in `f64`. Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Runs function `function` in `f32` (each float argument rounded to `f32`). Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

// ---- Numbers with an uncertainty: `rm_sections_wasm_call_u` ----

use ricemath_sections::uncertain::{Propagated, Unavailable, Uncertain, UncertainError};

type UField<T> = Result<Uncertain<T>, Unavailable>;
type URaw<T, const N: usize, const M: usize> =
    Result<([UField<T>; M], [[T; N]; M]), UncertainError>;

/// Status: a standard deviation is negative, infinite or NaN (`name` is the input).
pub const RM_SECTIONS_WASM_BAD_STD_DEV: i32 = 8;
/// Status: the correlation matrix is not valid.
pub const RM_SECTIONS_WASM_BAD_CORRELATION: i32 = 9;
/// Status: every output is unavailable.
pub const RM_SECTIONS_WASM_UNAVAILABLE: i32 = 10;

fn uncertain_record(status: i32, name: &str, reason: &str) -> RmSectionsError {
    let mut r = RmSectionsError { status, ..EMPTY };
    text(&mut r.name, name);
    text(&mut r.reason, reason);
    r
}

fn uncertain_fault(e: UncertainError) -> RmSectionsError {
    match e {
        UncertainError::BadStdDev { input } => uncertain_record(
            RM_SECTIONS_WASM_BAD_STD_DEV,
            input,
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            uncertain_record(RM_SECTIONS_WASM_BAD_CORRELATION, "corr", reason)
        }
        UncertainError::Unavailable(u) => {
            uncertain_record(RM_SECTIONS_WASM_UNAVAILABLE, "", u.reason)
        }
        UncertainError::Plain(e) => error_record(&e),
        _ => uncertain_record(7, "", "unknown error"),
    }
}

/// Runs an uncertain function. `args` holds `value, std_dev` for each input, optionally followed
/// by the `N * N` correlation matrix, row-major. The result holds, for each output,
/// `value, std_dev, note` and the `N` gradient values. `note` is 0, or kind + 256 * (input + 1)
/// with kind 1 `near_limit` and kind 2 `unavailable` (value and `std_dev` are NaN).
fn uncertain_run<T: Float, const N: usize, const M: usize>(
    names: [&'static str; N],
    args: &[f64],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> URaw<T, N, M>,
) -> Result<Vec<f64>, RmSectionsError> {
    let at = |k: usize| T::from_f64(args.get(k).copied().unwrap_or(0.0));
    let corr = if args.len() == 2 * N {
        None
    } else if args.len() == 2 * N + N * N {
        Some(core::array::from_fn::<_, N, _>(|i| {
            core::array::from_fn::<_, N, _>(|j| at(2 * N + i * N + j))
        }))
    } else {
        return Err(bad_call_record("wrong argument count"));
    };
    let values = core::array::from_fn::<_, N, _>(|i| at(2 * i));
    let sds = core::array::from_fn::<_, N, _>(|i| at(2 * i + 1));
    let (fields, grad) = f(values, sds, corr.as_ref()).map_err(uncertain_fault)?;
    if let Some(Err(u)) = fields.first().filter(|_| fields.iter().all(Result::is_err)) {
        return Err(uncertain_record(RM_SECTIONS_WASM_UNAVAILABLE, "", u.reason));
    }
    let mut out = Vec::with_capacity(M * (3 + N));
    for (field, row) in fields.iter().zip(grad.iter()) {
        match field {
            Ok(u) => {
                let note = u.warning.map_or(0, |w| {
                    1 + names
                        .iter()
                        .position(|n| *n == w.input)
                        .map_or(0, |p| 256 * (p + 1))
                });
                let note = f64::from(u32::try_from(note).unwrap_or(0));
                out.extend([u.value.to_f64(), u.std_dev.to_f64(), note]);
            }
            Err(_) => out.extend([f64::NAN, f64::NAN, 2.0]),
        }
        out.extend(row.iter().map(|g| g.to_f64()));
    }
    Ok(out)
}

fn single_u<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> URaw<T, N, 1> {
    r.map(|p| ([Ok(p.output)], [p.gradient]))
}

fn moments_u<T: Float, const N: usize>(
    r: Result<transform::MomentsPropagated<T, N>, UncertainError>,
) -> URaw<T, N, 3> {
    r.map(|p| ([p.output.ixx, p.output.iyy, p.output.ixy], p.gradient))
}

fn principal_u<T: Float>(
    r: Result<transform::PrincipalPropagated<T>, UncertainError>,
) -> URaw<T, 3, 3> {
    r.map(|p| {
        ([p.output.i1, p.output.i2, p.output.theta], p.gradient)
    })
}

/// The uncertain form of function `function` (21 to 25 torsion, 29 shift, 30 rotate, 31 principal).
///
/// # Errors
/// Returns the error record of the call.
pub fn call_u<T: Float>(function: u32, args: &[f64]) -> Result<Vec<f64>, RmSectionsError> {
    match function {
        21 => uncertain_run(["diameter"], args, |v, s, c| {
            single_u(torsion::torsion_circle_propagate::<T>(v, s, c))
        }),
        22 => uncertain_run(["diameter", "thickness"], args, |v, s, c| {
            single_u(torsion::torsion_hollow_circle_propagate::<T>(v, s, c))
        }),
        23 => uncertain_run(["width", "height"], args, |v, s, c| {
            single_u(torsion::torsion_ellipse_propagate::<T>(v, s, c))
        }),
        24 => uncertain_run(["side"], args, |v, s, c| {
            single_u(torsion::torsion_equilateral_triangle_propagate::<T>(
                v, s, c,
            ))
        }),
        25 => uncertain_run(["width", "height"], args, |v, s, c| {
            single_u(torsion::torsion_rectangle_propagate::<T>(v, s, c))
        }),
        29 => uncertain_run(
            ["ixx", "iyy", "ixy", "area", "dx", "dy"],
            args,
            |v, s, c| moments_u(transform::shift_propagate::<T>(v, s, c)),
        ),
        30 => uncertain_run(["ixx", "iyy", "ixy", "angle"], args, |v, s, c| {
            moments_u(transform::rotate_propagate::<T>(v, s, c))
        }),
        31 => uncertain_run(["ixx", "iyy", "ixy"], args, |v, s, c| {
            principal_u(transform::principal_propagate::<T>(v, s, c))
        }),
        _ => Err(bad_call_record("no uncertain form")),
    }
}

fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let state = &mut *cell.borrow_mut();
        match call_u::<T>(function, &state.args) {
            Ok(values) => {
                state.result = values;
                state.error = EMPTY;
                0
            }
            Err(record) => {
                state.result.clear();
                state.error = record;
                record.status
            }
        }
    })
}

/// Runs the uncertain form of function `function` in `f64`. Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_call_u(function: u32) -> i32 {
    run_u::<f64>(function)
}

/// Runs the uncertain form of function `function` in `f32`. Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_call_f32_u(function: u32) -> i32 {
    run_u::<f32>(function)
}

/// Address of the result `f64` list for this thread.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_result_ptr() -> u32 {
    STATE.with(|cell| addr(cell.borrow_mut().result.as_mut_ptr().cast()))
}

/// Number of result values from the last call on this thread.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}

/// Address of the calling-thread [`RmSectionsError`] record.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_error_ptr() -> u32 {
    STATE.with(|cell| addr(core::ptr::addr_of!(cell.borrow().error).cast()))
}

/// Number of function numbers (`44`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_function_count() -> u32 {
    44
}

/// Address of the function name, or `0` when `function` is above 43.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_function_name(function: u32) -> u32 {
    FUNCTION_NAMES
        .get(function as usize)
        .map_or(0, |name| addr(name.as_ptr().cast()))
}

/// Address of the status name. Status 100 is `bad_call`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_status_name(status: i32) -> u32 {
    addr(status_name_ptr(status).cast())
}

/// Address of the core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_wasm_version() -> u32 {
    addr(version_ptr().cast())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_number_conversion_boundaries() {
        // Given integer arguments across the u32 range, conversion preserves them exactly.
        for value in [0, 1, 2, 3, 65_535, 65_536, 1_u32 << 31, u32::MAX] {
            assert_eq!(whole_u32(f64::from(value)), Some(value));
        }
        assert_eq!(whole_u32(-0.0), Some(0));
        // Adjacent fractional values, non-finite values, and overflow are rejected.
        for value in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -1.0,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            0.5,
            2.5,
            f64::from_bits(3.0_f64.to_bits() - 1),
            f64::from_bits(3.0_f64.to_bits() + 1),
            f64::from_bits(f64::from(u32::MAX).to_bits() - 1),
            4_294_967_296.0,
        ] {
            assert_eq!(whole_u32(value), None, "{value:?}");
        }
    }

    #[test]
    fn error_record_type_is_owned_by_wasm() {
        assert!(core::any::type_name::<RmSectionsError>().starts_with("ricemath_sections_wasm::"));
    }

    #[test]
    fn error_record_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmSectionsError>(), 120);
        assert_eq!(offset_of!(RmSectionsError, count), 0);
        assert_eq!(offset_of!(RmSectionsError, status), 8);
        assert_eq!(offset_of!(RmSectionsError, name), 12);
        assert_eq!(offset_of!(RmSectionsError, reason), 40);
    }

    #[test]
    fn error_record_text_is_cut_by_bytes_and_zero_terminated() {
        let name = "abcdefghijklmnopqrstuvwxyzéextra";
        let reason =
            "01234567890123456789012345678901234567890123456789012345678901234567890123456789";
        let record = error_record(&Error::InvalidInput { name, reason });
        let expected_name = b"abcdefghijklmnopqrstuvwxyz\xc3\0".map(|b| c_char::from_ne_bytes([b]));
        assert_eq!(record.name, expected_name);
        assert_eq!(
            record.reason,
            b"0123456789012345678901234567890123456789012345678901234567890123456789012345678\0"
                .map(|b| c_char::from_ne_bytes([b]))
        );
        assert_eq!(
            error_record(&Error::OutOfRange { name }).name,
            expected_name
        );
    }

    #[test]
    fn error_record_fields() {
        assert_eq!(
            error_record(&Error::InvalidInput { name: "width", reason: "must be positive" }),
            RmSectionsError {
                count: 0,
                status: 1,
                name: b"width\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".map(|b| c_char::from_ne_bytes([b])),
                reason: b"must be positive\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".map(|b| c_char::from_ne_bytes([b])),
            }
        );
        assert_eq!(
            error_record(&Error::TooFewVertices { count: 2 }),
            RmSectionsError {
                count: 2,
                status: 2,
                name: [0; 28],
                reason: [0; 80],
            }
        );
        assert_eq!(
            error_record(&Error::ZeroArea),
            RmSectionsError {
                count: 0,
                status: 3,
                name: [0; 28],
                reason: [0; 80],
            }
        );
        assert_eq!(
            error_record(&Error::OutOfRange { name: "ixx" }),
            RmSectionsError {
                count: 0,
                status: 4,
                name: b"ixx\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"
                    .map(|b| c_char::from_ne_bytes([b])),
                reason: [0; 80],
            }
        );
    }

    trait Widen: Float {
        fn widen(self) -> f64;
    }
    impl Widen for f64 {
        fn widen(self) -> f64 {
            self
        }
    }
    impl Widen for f32 {
        fn widen(self) -> f64 {
            f64::from(self)
        }
    }

    fn widen_all<T: Widen>(fields: &[T]) -> Vec<f64> {
        fields.iter().copied().map(Widen::widen).collect()
    }

    fn section_bits<T: Widen>(section: &Section<T>) -> Vec<f64> {
        let c = section_to_c(section);
        widen_all(&[
            c.area,
            c.cx,
            c.cy,
            c.ixx,
            c.iyy,
            c.ixy,
            c.polar,
            c.i1,
            c.i2,
            c.theta,
            c.rx,
            c.ry,
            c.r1,
            c.r2,
            c.c_left,
            c.c_right,
            c.c_bottom,
            c.c_top,
            c.zx_bottom,
            c.zx_top,
            c.zy_left,
            c.zy_right,
            c.zpx,
            c.zpy,
        ])
    }

    fn check<T: Widen>(function: u32, args: &[f64], expect: Vec<f64>) {
        let mut out = Vec::new();
        call::<T>(function, args, &mut out).unwrap();
        assert_eq!(out.len(), expect.len(), "{function}");
        for (i, (got, want)) in out.iter().zip(expect).enumerate() {
            assert_eq!(got.to_bits(), want.to_bits(), "{function} [{i}]");
        }
    }

    fn sec<T: Float>(shape: Result<impl Shape<T>, Error>) -> Section<T> {
        shape.unwrap().section().unwrap()
    }

    fn each_function<T: Widen>() {
        let t = T::from_f64;
        check::<T>(
            0,
            &[4.0, 6.0],
            section_bits(&sec(basic::Rectangle::new(t(4.0), t(6.0)))),
        );
        check::<T>(1, &[2.0], section_bits(&sec(basic::Circle::new(t(2.0)))));
        check::<T>(
            2,
            &[1.0, 0.1],
            section_bits(&sec(basic::HollowCircle::new(t(1.0), t(0.1)))),
        );
        check::<T>(
            3,
            &[4.0, 6.0, 1.0],
            section_bits(&sec(hollow_box_ellipse::HollowRectangle::new(
                t(4.0),
                t(6.0),
                t(1.0),
            ))),
        );
        check::<T>(
            4,
            &[2.0, 4.0],
            section_bits(&sec(hollow_box_ellipse::Ellipse::new(t(2.0), t(4.0)))),
        );
        check::<T>(
            5,
            &[4.0, 2.0, 2.0, 1.0],
            section_bits(&sec(hollow_box_ellipse::HollowEllipse::new(
                t(4.0),
                t(2.0),
                t(2.0),
                t(1.0),
            ))),
        );
        check::<T>(
            6,
            &[6.0, 6.0, 3.0],
            section_bits(&sec(straight::Triangle::new(t(6.0), t(6.0), t(3.0)))),
        );
        check::<T>(
            7,
            &[2.0, 2.0, 6.0],
            section_bits(&sec(straight::Trapezoid::new(t(2.0), t(2.0), t(6.0)))),
        );
    }

    fn curved_shapes<T: Widen>() {
        let t = T::from_f64;
        let half_pi = core::f64::consts::FRAC_PI_2;
        check::<T>(
            8,
            &[6.0, 1.0],
            section_bits(&sec(straight::RegularPolygon::new(6, t(1.0)))),
        );
        check::<T>(
            9,
            &[1.0, half_pi],
            section_bits(&sec(circular::CircularSector::new(t(1.0), t(half_pi)))),
        );
        check::<T>(
            10,
            &[1.0, half_pi],
            section_bits(&sec(segment::CircularSegment::new(t(1.0), t(half_pi)))),
        );
        check::<T>(
            11,
            &[2.0],
            section_bits(&sec(circular::Semicircle::new(t(2.0)))),
        );
        check::<T>(
            12,
            &[10.0, 6.0, 1.0, 4.0, 0.5, 0.5],
            section_bits(&sec(i_shape::IShape::new(
                t(10.0),
                t(6.0),
                t(1.0),
                t(4.0),
                t(0.5),
                t(0.5),
            ))),
        );
        check::<T>(
            13,
            &[10.0, 6.0, 1.0, 0.5],
            section_bits(&sec(i_shape::IShape::symmetric(
                t(10.0),
                t(6.0),
                t(1.0),
                t(0.5),
            ))),
        );
    }

    fn built_up_shapes<T: Widen>() {
        let t = T::from_f64;
        check::<T>(
            14,
            &[10.0, 4.0, 1.0, 1.0],
            section_bits(&sec(channel_tee::Channel::new(
                t(10.0),
                t(4.0),
                t(1.0),
                t(1.0),
            ))),
        );
        check::<T>(
            15,
            &[10.0, 4.0, 1.0, 2.0],
            section_bits(&sec(channel_tee::Tee::new(t(10.0), t(4.0), t(1.0), t(2.0)))),
        );
        check::<T>(
            16,
            &[4.0, 3.0, 1.0],
            section_bits(&sec(angle_z::Angle::new(t(4.0), t(3.0), t(1.0)))),
        );
        check::<T>(
            17,
            &[3.0, 1.0],
            section_bits(&sec(angle_z::Angle::equal(t(3.0), t(1.0)))),
        );
        check::<T>(
            18,
            &[6.0, 3.0, 1.0, 0.5],
            section_bits(&sec(angle_z::ZShape::new(t(6.0), t(3.0), t(1.0), t(0.5)))),
        );
        let vertices = [
            [t(0.0), t(0.0)],
            [t(4.0), t(0.0)],
            [t(4.0), t(6.0)],
            [t(0.0), t(6.0)],
        ];
        let flat = [0.0, 0.0, 4.0, 0.0, 4.0, 6.0, 0.0, 6.0];
        check::<T>(19, &flat, section_bits(&polygon(&vertices).unwrap()));
        let part = sec(basic::Rectangle::new(t(4.0), t(6.0)));
        let mut acc = composite::Composite::new();
        acc.add(&part, t(0.0), t(0.0), t(0.0), t(1.0)).unwrap();
        check::<T>(
            20,
            &[0.0, 4.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            section_bits(&acc.section().unwrap()),
        );
    }

    fn torsion_values<T: Widen>() {
        let t = T::from_f64;
        check::<T>(
            21,
            &[2.0],
            widen_all(&[torsion::torsion_circle(t(2.0)).unwrap()]),
        );
        check::<T>(
            22,
            &[1.0, 0.1],
            widen_all(&[torsion::torsion_hollow_circle(t(1.0), t(0.1)).unwrap()]),
        );
        check::<T>(
            23,
            &[2.0, 4.0],
            widen_all(&[torsion::torsion_ellipse(t(2.0), t(4.0)).unwrap()]),
        );
        check::<T>(
            24,
            &[2.0],
            widen_all(&[torsion::torsion_equilateral_triangle(t(2.0)).unwrap()]),
        );
        check::<T>(
            25,
            &[4.0, 6.0],
            widen_all(&[torsion::torsion_rectangle(t(4.0), t(6.0)).unwrap()]),
        );
        check::<T>(
            26,
            &[4.0, 8.0, 0.01],
            widen_all(&[torsion::torsion_thin_wall_closed(t(4.0), &[[t(8.0), t(0.01)]]).unwrap()]),
        );
        check::<T>(
            27,
            &[2.0, 0.01],
            widen_all(&[torsion::torsion_thin_wall_open_approx(&[[t(2.0), t(0.01)]]).unwrap()]),
        );
    }

    fn plastic_and_transforms<T: Widen>() {
        let t = T::from_f64;
        let half_pi = core::f64::consts::FRAC_PI_2;
        let vertices = [
            [t(0.0), t(0.0)],
            [t(4.0), t(0.0)],
            [t(4.0), t(6.0)],
            [t(0.0), t(6.0)],
        ];
        let flat = [0.0, 0.0, 4.0, 0.0, 4.0, 6.0, 0.0, 6.0];
        let plastic = plastic::polygon_plastic(&vertices).unwrap();
        check::<T>(
            28,
            &flat,
            widen_all(&[plastic.zpx, plastic.zpy, plastic.x_pna, plastic.y_pna]),
        );
        let shifted = transform::shift(
            Moments {
                ixx: t(1.0),
                iyy: t(2.0),
                ixy: t(0.0),
            },
            t(3.0),
            t(0.5),
            t(-1.0),
        );
        check::<T>(
            29,
            &[1.0, 2.0, 0.0, 3.0, 0.5, -1.0],
            widen_all(&[shifted.ixx, shifted.iyy, shifted.ixy]),
        );
        let turned = transform::rotate(
            Moments {
                ixx: t(3.0),
                iyy: t(1.0),
                ixy: t(0.0),
            },
            t(half_pi),
        );
        check::<T>(
            30,
            &[3.0, 1.0, 0.0, half_pi],
            widen_all(&[turned.ixx, turned.iyy, turned.ixy]),
        );
        let principal = transform::principal(Moments {
            ixx: t(2.0),
            iyy: t(2.0),
            ixy: t(-1.0),
        });
        check::<T>(
            31,
            &[2.0, 2.0, -1.0],
            widen_all(&[principal.i1, principal.i2, principal.theta]),
        );
        STATE.with(|cell| cell.borrow_mut().args = vec![4.0, 6.0]);
        assert_eq!(run::<T>(0), 0);
        let stored = STATE.with(|cell| {
            let state = cell.borrow();
            assert_eq!(state.error, EMPTY);
            state.result.clone()
        });
        let mut direct = Vec::new();
        call::<T>(0, &[4.0, 6.0], &mut direct).unwrap();
        assert_eq!(stored.len(), direct.len());
        for (got, want) in stored.iter().zip(direct) {
            assert_eq!(got.to_bits(), want.to_bits());
        }
    }

    #[test]
    fn each_function_matches_the_core_bits() {
        every_group::<f64>();
        every_group::<f32>();
    }

    fn every_group<T: Widen>() {
        each_function::<T>();
        curved_shapes::<T>();
        built_up_shapes::<T>();
        torsion_values::<T>();
        plastic_and_transforms::<T>();
    }

    fn reason_text(reason: &[c_char; 80]) -> String {
        let bytes: Vec<u8> = reason
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| byte.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).unwrap()
    }

    fn assert_bad(function: u32, args: &[f64], text: &str) {
        STATE.with(|cell| cell.borrow_mut().args = args.to_vec());
        assert_eq!(run::<f64>(function), RM_SECTIONS_WASM_BAD_CALL);
        STATE.with(|cell| {
            let state = cell.borrow();
            assert_eq!(state.result.len(), 0);
            assert_eq!(state.error.status, RM_SECTIONS_WASM_BAD_CALL);
            assert_eq!(state.error.count, 0);
            assert!(state.error.name.iter().all(|byte| *byte == 0));
            assert_eq!(reason_text(&state.error.reason), text);
        });
    }

    #[test]
    fn bad_calls_return_100_and_an_empty_result() {
        assert_bad(44, &[], "unknown function");
        assert_bad(0, &[1.0, 2.0, 3.0], "wrong argument count");
        assert_bad(19, &[0.0, 0.0, 1.0, 0.0, 1.0], "odd pair list");
        assert_bad(8, &[2.5, 1.0], "bad sides");
        assert_bad(20, &[0.0; 10], "wrong argument count");
    }

    #[test]
    fn core_errors_fill_the_record_and_clear_the_result() {
        STATE.with(|cell| cell.borrow_mut().args = vec![0.0, 6.0]);
        assert_eq!(run::<f64>(0), 1);
        let record = STATE.with(|cell| {
            let state = cell.borrow();
            assert_eq!(state.result.len(), 0);
            state.error
        });
        let err = basic::Rectangle::new(0.0, 6.0).unwrap_err();
        assert_eq!(record, error_record(&err));
        assert_eq!(
            record.name,
            error_record(&Error::InvalidInput {
                name: "width",
                reason: ""
            })
            .name
        );
        STATE.with(|cell| cell.borrow_mut().args = vec![0.0, 0.0, 1.0, 0.0]);
        assert_eq!(run::<f64>(19), 2);
        let record = STATE.with(|cell| {
            let state = cell.borrow();
            assert_eq!(state.result.len(), 0);
            state.error
        });
        let err = polygon(&[[0.0, 0.0], [1.0, 0.0]]).unwrap_err();
        assert_eq!(record, error_record(&err));
    }

    #[test]
    fn names_follow_the_fixture_lists() {
        assert_eq!(FUNCTION_NAMES.len(), 44);
        let src = include_str!("../../tests/fixtures.rs");
        let mut from = 0;
        for name in FUNCTION_NAMES.iter().take(28) {
            let needle = format!("\"{}\"", name.to_str().unwrap());
            let at = src
                .get(from..)
                .unwrap()
                .find(&needle)
                .unwrap_or_else(|| panic!("missing {needle}"));
            from += at + needle.len();
        }
        assert_eq!(rm_sections_wasm_function_count(), 44);
        assert_eq!(rm_sections_wasm_function_name(44), 0);
        assert_eq!(FUNCTION_NAMES[0].to_bytes(), b"rectangle");
        assert_eq!(
            FUNCTION_NAMES[27].to_bytes(),
            b"torsion_thin_wall_open_approx"
        );
        assert_eq!(FUNCTION_NAMES[28].to_bytes(), b"polygon_plastic");
        assert_eq!(FUNCTION_NAMES[31].to_bytes(), b"principal");
        assert_eq!(FUNCTION_NAMES[32].to_bytes(), b"fem_torsion_constant");
        assert_eq!(FUNCTION_NAMES[36].to_bytes(), b"fem_shear_areas_cowper");
    }

    fn fem_each<T: Widen>() {
        // Rectangle 2 by 1, split in 2 by 2 cells of two triangles.
        let mut nodes = Vec::new();
        for j in 0..3_u32 {
            for i in 0..3_u32 {
                nodes.push([T::from_f64(f64::from(i)), T::from_f64(f64::from(j) / 2.0)]);
            }
        }
        let mut tris = Vec::new();
        for j in 0..2_usize {
            for i in 0..2_usize {
                let a = j * 3 + i;
                tris.push([a, a + 1, a + 4]);
                tris.push([a, a + 4, a + 3]);
            }
        }
        let mut mesh = vec![9.0];
        mesh.extend(nodes.iter().flat_map(|p| p.map(Float::to_f64)));
        mesh.extend(
            tris.iter()
                .flatten()
                .map(|v| f64::from(u32::try_from(*v).unwrap())),
        );
        let mut work = vec![T::from_f64(0.0); fem::shear_work_len(9)];
        let nu = 0.3;
        let mut shear = vec![T::from_f64(nu).to_f64()];
        shear.extend(&mesh);
        check::<T>(
            32,
            &mesh,
            widen_all(&[fem::torsion_constant_fem(&nodes, &tris, &mut work).unwrap()]),
        );
        check::<T>(
            33,
            &mesh,
            widen_all(&[fem::warping_constant_fem(&nodes, &tris, &mut work).unwrap()]),
        );
        check::<T>(
            34,
            &mesh,
            widen_all(&fem::shear_centre_trefftz(&nodes, &tris, &mut work).unwrap()),
        );
        let p = fem::shear_areas_pilkey(&nodes, &tris, T::from_f64(nu), &mut work).unwrap();
        check::<T>(35, &shear, widen_all(&[p.asy, p.asz, p.ky, p.kz]));
        let c = fem::shear_areas_cowper(&nodes, &tris, T::from_f64(nu), &mut work).unwrap();
        check::<T>(36, &shear, widen_all(&[c.asy, c.asz, c.ky, c.kz]));
        assert_bad(32, &[9.0, 0.0], "wrong argument count");
        assert_bad(32, &[1.5], "bad node count");
    }

    #[test]
    fn fem_functions_match_the_core_bits() {
        fem_each::<f64>();
        fem_each::<f32>();
    }

    #[test]
    fn status_name_of_100_is_bad_call_and_version_matches() {
        // SAFETY: status 100 selects the static `c"bad_call"`; status 1 selects the static
        // string from `rm_sections_status_name`. Both are zero-terminated and live forever.
        let bad = unsafe { CStr::from_ptr(status_name_ptr(RM_SECTIONS_WASM_BAD_CALL)) };
        // SAFETY: status 1 selects a static zero-terminated string.
        let invalid = unsafe { CStr::from_ptr(status_name_ptr(1)) };
        assert_eq!(bad.to_bytes(), b"bad_call");
        assert_eq!(invalid.to_bytes(), b"invalid_input");
        assert_eq!(rm_sections_wasm_status_name(100), addr(bad.as_ptr().cast()));
        // SAFETY: `version_ptr` returns the core version as a static zero-terminated string.
        let version = unsafe { CStr::from_ptr(version_ptr()) };
        assert_eq!(version.to_str().unwrap(), ricemath_sections::VERSION);
        assert_eq!(rm_sections_wasm_version(), addr(version.as_ptr().cast()));
    }
}
