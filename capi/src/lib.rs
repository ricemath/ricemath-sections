//! C interface for section properties with stateless error codes.

use core::ffi::c_char;
use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Composite, Ellipse, Error, Float,
    HollowCircle, HollowEllipse, HollowRectangle, IShape, Moments, Principal, Rectangle,
    RegularPolygon, Section, Semicircle, Shape, Tee, Trapezoid, Triangle, VERSION, ZShape, fem,
    plastic, polygon, torsion, transform,
};
pub mod uncertain;
mod number_forms;
pub use number_forms::*;
/// Status: ok.
pub const RM_SECTIONS_OK: i32 = 0;
/// Status: invalid input.
pub const RM_SECTIONS_INVALID_INPUT: i32 = 1;
/// Status: too few vertices.
pub const RM_SECTIONS_TOO_FEW_VERTICES: i32 = 2;
/// Status: zero area.
pub const RM_SECTIONS_ZERO_AREA: i32 = 3;
/// Status: out of range.
pub const RM_SECTIONS_OUT_OF_RANGE: i32 = 4;
/// Status: null pointer.
pub const RM_SECTIONS_NULL_POINTER: i32 = 5;
/// Status: panic.
pub const RM_SECTIONS_PANIC: i32 = 6;
/// Status: unknown error.
pub const RM_SECTIONS_UNKNOWN_ERROR: i32 = 7;
/// Returns the C status of a core error, including future variants.
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_SECTIONS_INVALID_INPUT,
        Error::TooFewVertices { .. } => RM_SECTIONS_TOO_FEW_VERTICES,
        Error::ZeroArea => RM_SECTIONS_ZERO_AREA,
        Error::OutOfRange { .. } => RM_SECTIONS_OUT_OF_RANGE,
        _ => RM_SECTIONS_UNKNOWN_ERROR,
    }
}
fn core_error(e: &Error) -> (i32, &'static str) {
    (
        error_status(e),
        match e {
            Error::InvalidInput { name, .. } => name,
            _ => "",
        },
    )
}
fn error_code(kind: i32, name: &str, args: &[&str]) -> i32 {
    let name = if name == "vertices" && args.first() == Some(&"xy") {
        "xy"
    } else if kind == RM_SECTIONS_INVALID_INPUT && args.first() == Some(&"parts") {
        "parts"
    } else {
        name
    };
    let position = args
        .iter()
        .position(|arg| *arg == name)
        .and_then(|p| i32::try_from(p).ok());
    kind + position.map_or(0, |p| 256 * (p + 1))
}
/// Caller-owned error details shared by the f64 and f32 interfaces.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsErrorDetail {
    /// Encoded error kind and C argument position.
    pub code: i32,
    /// Valid numeric fields, selected by `RM_SECTIONS_DETAIL_*` bits.
    pub set: u32,
    /// Expected count; zero unless its bit is set.
    pub expected: u64,
    /// Observed count; zero unless its bit is set.
    pub found: u64,
    /// Item index; zero unless its bit is set.
    pub index: u64,
    /// Expected numeric value; zero unless its bit is set.
    pub expected_value: f64,
    /// Observed numeric value; zero unless its bit is set.
    pub found_value: f64,
    /// Core field name as zero-terminated UTF-8; empty means none.
    pub field: [c_char; 32],
    /// Core reason as zero-terminated UTF-8; empty means none.
    pub reason: [c_char; 128],
}
/// The expected count is present.
pub const RM_SECTIONS_DETAIL_EXPECTED: u32 = 1;
/// The observed count is present.
pub const RM_SECTIONS_DETAIL_FOUND: u32 = 2;
/// The item index is present.
pub const RM_SECTIONS_DETAIL_INDEX: u32 = 4;
/// The expected numeric value is present.
pub const RM_SECTIONS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The observed numeric value is present.
pub const RM_SECTIONS_DETAIL_FOUND_VALUE: u32 = 16;

/// Compact core fault, converted to caller-owned details when needed.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    found: Option<u64>,
}
/// Maps a core error using the C argument list, retaining the original field name.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (kind, name) = core_error(e);
    let mut fault = Fault {
        code: error_code(kind, name, inputs),
        field: "",
        reason: "",
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::TooFewVertices { count } => fault.found = u64::try_from(*count).ok(),
        Error::OutOfRange { name } => fault.field = name,
        _ => {}
    }
    fault
}
impl Fault {
    /// Produces zero-filled details with only the available numeric fields marked.
    #[must_use]
    pub fn detail(&self) -> RmSectionsErrorDetail {
        let mut detail = RmSectionsErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(found) = self.found {
            detail.found = found;
            detail.set |= RM_SECTIONS_DETAIL_FOUND;
        }
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}
fn copy_text(destination: &mut [c_char], text: &str) {
    destination.fill(0);
    let capacity = destination.len().saturating_sub(1);
    let end = text
        .char_indices()
        .map(|(i, c)| i + c.len_utf8())
        .take_while(|end| *end <= capacity)
        .last()
        .unwrap_or(0);
    for (slot, byte) in destination.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
macro_rules! section {
    ($($field:ident),*) => {
        /// C section in core field order. `zpx` and `zpy` are NaN for `None`;
        /// the core never returns a NaN field.
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct RmSectionsSection<T> {
            $(#[doc = concat!("Core section field `", stringify!($field), "`.")]
            pub $field: T,)*
            /// Plastic modulus about x, or NaN.
            pub zpx: T,
            /// Plastic modulus about y, or NaN.
            pub zpy: T,
        }
        /// Converts core properties to their C representation.
        #[must_use]
        pub fn section_to_c<T: Float>(s: &Section<T>) -> RmSectionsSection<T> {
            RmSectionsSection { $($field: s.$field,)*
                zpx: s.zpx.unwrap_or_else(|| T::from_f64(f64::NAN)),
                zpy: s.zpy.unwrap_or_else(|| T::from_f64(f64::NAN)) }
        }
    };
}
section!(
    area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom,
    c_top, zx_bottom, zx_top, zy_left, zy_right
);
unsafe fn run<T: Float>(
    out: *mut RmSectionsSection<T>,
    args: &[&str],
    f: impl FnOnce() -> Result<Section<T>, Error>,
) -> Result<(), Fault> {
    // SAFETY: caller guarantees the output requirements; run_array checks null before writing.
    unsafe {
        run_array(out, args, || {
            f().map(|s| section_to_c(&s))
                .map_err(|e| fault_of(&e, args))
        })
    }
}
macro_rules! shape {
    ($f64:ident, $f32:ident, $shape:ident::$ctor:ident($($arg:ident: $kind:ident),* $(,)?)) => {
        shape!(@one $f64, f64, $shape::$ctor($($arg: $kind),*));
        shape!(@one $f32, f32, $shape::$ctor($($arg: $kind),*));
    };
    (@type T, $t:ty) => { $t };
    (@type u32, $t:ty) => { u32 };
    (@one $name:ident, $t:ty, $shape:ident::$ctor:ident($($arg:ident: $kind:ident),* $(,)?)) => {
        #[doc = concat!("Section properties from `", stringify!($shape), "::", stringify!($ctor), "`.")]
        /// # Safety
        /// A non-null `out` must be aligned and writable for one section, with no concurrent access.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: shape!(@type $kind, $t),)* out: *mut RmSectionsSection<$t>, detail: *mut RmSectionsErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            let result = unsafe { run(out, &[$(stringify!($arg),)* "out"], || $shape:: $ctor($($arg),*)?.section()) };
            finish(result, detail)
        }
    };
}
shape! { rm_sections_rectangle, rm_sections_rectangle_f32, Rectangle::new(width: T, height: T) }
shape! { rm_sections_circle, rm_sections_circle_f32, Circle::new(diameter: T) }
shape! { rm_sections_hollow_circle, rm_sections_hollow_circle_f32, HollowCircle::new(diameter: T, thickness: T) }
shape! { rm_sections_hollow_rectangle, rm_sections_hollow_rectangle_f32, HollowRectangle::new(width: T, height: T, thickness: T) }
shape! { rm_sections_hollow_rectangle_rounded, rm_sections_hollow_rectangle_rounded_f32, HollowRectangle::rounded(width: T, height: T, thickness: T, outer_radius: T) }
shape! { rm_sections_ellipse, rm_sections_ellipse_f32, Ellipse::new(width: T, height: T) }
shape! { rm_sections_hollow_ellipse, rm_sections_hollow_ellipse_f32, HollowEllipse::new(width: T, height: T, inner_width: T, inner_height: T) }
shape! { rm_sections_triangle, rm_sections_triangle_f32, Triangle::new(base: T, height: T, apex_offset: T) }
shape! { rm_sections_trapezoid, rm_sections_trapezoid_f32, Trapezoid::new(bottom_width: T, top_width: T, height: T) }
shape! { rm_sections_regular_polygon, rm_sections_regular_polygon_f32, RegularPolygon::new(sides: u32, circumradius: T) }
shape! { rm_sections_circular_sector, rm_sections_circular_sector_f32, CircularSector::new(radius: T, half_angle: T) }
shape! { rm_sections_circular_segment, rm_sections_circular_segment_f32, CircularSegment::new(radius: T, half_angle: T) }
shape! { rm_sections_semicircle, rm_sections_semicircle_f32, Semicircle::new(diameter: T) }
shape! { rm_sections_i_shape, rm_sections_i_shape_f32, IShape::new( depth: T, top_width: T, top_thickness: T, bottom_width: T, bottom_thickness: T, web_thickness: T) }
shape! { rm_sections_i_shape_symmetric, rm_sections_i_shape_symmetric_f32, IShape::symmetric(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
shape! { rm_sections_i_shape_symmetric_filleted, rm_sections_i_shape_symmetric_filleted_f32, IShape::symmetric_filleted(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, root_radius: T) }
shape! { rm_sections_channel, rm_sections_channel_f32, Channel::new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
shape! { rm_sections_tee, rm_sections_tee_f32, Tee::new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
shape! { rm_sections_channel_filleted, rm_sections_channel_filleted_f32, Channel::filleted(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, root_radius: T) }
shape! { rm_sections_tee_filleted, rm_sections_tee_filleted_f32, Tee::filleted(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, root_radius: T) }
shape! { rm_sections_angle_filleted, rm_sections_angle_filleted_f32, Angle::filleted(leg_x: T, leg_y: T, thickness: T, root_radius: T) }
shape! { rm_sections_i_shape_symmetric_tapered, rm_sections_i_shape_symmetric_tapered_f32, IShape::symmetric_tapered(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, slope: T) }
shape! { rm_sections_channel_tapered, rm_sections_channel_tapered_f32, Channel::tapered(depth: T, flange_width: T, flange_thickness: T, web_thickness: T, slope: T) }
shape! { rm_sections_angle, rm_sections_angle_f32, Angle::new(leg_x: T, leg_y: T, thickness: T) }
shape! { rm_sections_angle_equal, rm_sections_angle_equal_f32, Angle::equal(leg: T, thickness: T) }
shape! { rm_sections_z_shape, rm_sections_z_shape_f32, ZShape::new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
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

// The table keeps the public shape numbers and their constructor dispatch together.
macro_rules! shape_numbers {
    ($($name:ident = $number:literal => $shape:ident::$ctor:ident($($index:literal),*);)*) => {
        $(#[doc = concat!("Shape number for `", stringify!($shape), "::", stringify!($ctor), "`.")]
        pub const $name: u32 = $number;)*
        /// Builds a core section using the leading dimensions in `params`.
        /// Unused dimensions are ignored. Regular polygon sides must fit in `u32` exactly.
        /// # Errors
        /// Returns the constructor or section error, or invalid `shape` or `sides` input.
        pub fn shape_section<T: Float>(shape: u32, params: &[T; 6]) -> Result<Section<T>, Error> {
            match shape {
                $($name => $shape::$ctor($(params[$index]),*)?.section(),)*
                RM_SECTIONS_SHAPE_REGULAR_POLYGON => {
                    let sides = whole_u32(params[0].to_f64()).ok_or(Error::InvalidInput {
                        name: "sides", reason: "must be a whole number"
                    })?;
                    RegularPolygon::new(sides, params[1])?.section()
                }
                _ => Err(Error::InvalidInput { name: "shape", reason: "is not a shape number" }),
            }
        }
    };
}
/// Shape number for a regular polygon.
pub const RM_SECTIONS_SHAPE_REGULAR_POLYGON: u32 = 8;
shape_numbers! {
    RM_SECTIONS_SHAPE_RECTANGLE = 0 => Rectangle::new(0, 1);
    RM_SECTIONS_SHAPE_CIRCLE = 1 => Circle::new(0);
    RM_SECTIONS_SHAPE_HOLLOW_CIRCLE = 2 => HollowCircle::new(0, 1);
    RM_SECTIONS_SHAPE_HOLLOW_RECTANGLE = 3 => HollowRectangle::new(0, 1, 2);
    RM_SECTIONS_SHAPE_ELLIPSE = 4 => Ellipse::new(0, 1);
    RM_SECTIONS_SHAPE_HOLLOW_ELLIPSE = 5 => HollowEllipse::new(0, 1, 2, 3);
    RM_SECTIONS_SHAPE_TRIANGLE = 6 => Triangle::new(0, 1, 2);
    RM_SECTIONS_SHAPE_TRAPEZOID = 7 => Trapezoid::new(0, 1, 2);
    RM_SECTIONS_SHAPE_CIRCULAR_SECTOR = 9 => CircularSector::new(0, 1);
    RM_SECTIONS_SHAPE_CIRCULAR_SEGMENT = 10 => CircularSegment::new(0, 1);
    RM_SECTIONS_SHAPE_SEMICIRCLE = 11 => Semicircle::new(0);
    RM_SECTIONS_SHAPE_I_SHAPE = 12 => IShape::new(0, 1, 2, 3, 4, 5);
    RM_SECTIONS_SHAPE_I_SHAPE_SYMMETRIC = 13 => IShape::symmetric(0, 1, 2, 3);
    RM_SECTIONS_SHAPE_CHANNEL = 14 => Channel::new(0, 1, 2, 3);
    RM_SECTIONS_SHAPE_TEE = 15 => Tee::new(0, 1, 2, 3);
    RM_SECTIONS_SHAPE_ANGLE = 16 => Angle::new(0, 1, 2);
    RM_SECTIONS_SHAPE_ANGLE_EQUAL = 17 => Angle::equal(0, 1);
    RM_SECTIONS_SHAPE_Z_SHAPE = 18 => ZShape::new(0, 1, 2, 3);
}
/// C plastic moduli and neutral axes, in core field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsPlastic<T> {
    /// Plastic modulus about x.
    pub zpx: T,
    /// Plastic modulus about y.
    pub zpy: T,
    /// Vertical plastic neutral axis coordinate.
    pub x_pna: T,
    /// Horizontal plastic neutral axis coordinate.
    pub y_pna: T,
}
/// A standard shape, placed and weighted in a composite section.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsPart<T> {
    /// One of the `RM_SECTIONS_SHAPE_*` numbers.
    pub shape: u32,
    /// Dimensions in the order of the corresponding shape export; unused entries are ignored.
    pub params: [T; 6],
    /// Horizontal displacement after the turn.
    pub dx: T,
    /// Vertical displacement after the turn.
    pub dy: T,
    /// Turn about the shape frame origin, in radians.
    pub angle: T,
    /// Finite nonzero weight; negative for a hole.
    pub weight: T,
}
// Caller supplies a valid aligned array whenever its pointer and length pass these checks.
unsafe fn array<'a, T>(ptr: *const T, count: usize, name: &'static str) -> Result<&'a [T], Fault> {
    if ptr.is_null() {
        return Err(Fault {
            code: RM_SECTIONS_NULL_POINTER,
            field: name,
            reason: "the pointer is null",
            found: None,
        });
    }
    if count > isize::MAX as usize / size_of::<T>() {
        return Err(Fault {
            code: RM_SECTIONS_INVALID_INPUT,
            field: name,
            reason: "",
            found: None,
        });
    }
    // SAFETY: caller guarantees alignment, initialized elements and lifetime; null and byte length were checked.
    Ok(unsafe { core::slice::from_raw_parts(ptr, count) })
}
unsafe fn pairs<'a, T>(
    xy: *const T,
    count: usize,
    name: &'static str,
) -> Result<&'a [[T; 2]], Fault> {
    // SAFETY: caller provides count pairs; [T; 2] has the alignment of T. array checks null and total byte length.
    unsafe { array(xy.cast::<[T; 2]>(), count, name) }
}
unsafe fn run_array<C>(
    out: *mut C,
    args: &[&str],
    f: impl FnOnce() -> Result<C, Fault>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: error_code(RM_SECTIONS_NULL_POINTER, "out", args),
            field: "out",
            reason: "the pointer is null",
            found: None,
        });
    }
    match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(Ok(value)) => {
            // SAFETY: caller guarantees a valid aligned output disjoint from the input arrays.
            unsafe {
                out.write(value);
            }
            Ok(())
        }
        Ok(Err(mut fault)) => {
            if matches!(
                fault.code,
                RM_SECTIONS_INVALID_INPUT | RM_SECTIONS_NULL_POINTER
            ) {
                fault.code = error_code(fault.code, fault.field, args);
            }
            Err(fault)
        }
        Err(_) => Err(Fault {
            code: RM_SECTIONS_PANIC,
            field: "",
            reason: "the library had an internal error",
            found: None,
        }),
    }
}
// The export's caller guarantees a null or aligned, writable, disjoint detail pointer.
fn finish(result: Result<(), Fault>, detail: *mut RmSectionsErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
        found: None,
    });
    if !detail.is_null() {
        // SAFETY: the C caller guarantees one exclusive, aligned write when non-null.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}
macro_rules! array_exports {
    ($t:ty, $polygon:ident, $plastic:ident, $composite:ident) => {
        /// Polygon properties from `count` coordinate pairs (`2 * count` values).
        /// # Safety
        /// Non-null `xy` points to that many aligned initialized values, readable for the call.
        /// Non-null `out` is aligned and writable for one section and does not overlap `xy`.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $polygon(
            xy: *const $t,
            count: usize,
            out: *mut RmSectionsSection<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths before reads.
            let result = unsafe {
                run_array(out, &["xy", "count", "out"], || {
                    polygon::polygon(pairs(xy, count, "xy")?)
                        .map(|s| section_to_c(&s))
                        .map_err(|e| fault_of(&e, &["xy", "count", "out"]))
                })
            };
            finish(result, detail)
        }
        /// Plastic properties from `count` coordinate pairs (`2 * count` values).
        /// # Safety
        /// Non-null `xy` points to that many aligned initialized values, readable for the call.
        /// Non-null `out` is aligned and writable for one plastic result and does not overlap `xy`.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $plastic(
            xy: *const $t,
            count: usize,
            out: *mut RmSectionsPlastic<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths before reads.
            let result = unsafe {
                run_array(out, &["xy", "count", "out"], || {
                    plastic::polygon_plastic(pairs(xy, count, "xy")?)
                        .map(|p| RmSectionsPlastic {
                            zpx: p.zpx,
                            zpy: p.zpy,
                            x_pna: p.x_pna,
                            y_pna: p.y_pna,
                        })
                        .map_err(|e| fault_of(&e, &["xy", "count", "out"]))
                })
            };
            finish(result, detail)
        }
        /// Composite properties from `count` part records, accumulated in order.
        /// # Safety
        /// Non-null `parts` points to `count` aligned initialized part records, readable for the call.
        /// Non-null `out` is aligned and writable for one section and does not overlap `parts`.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $composite(
            parts: *const RmSectionsPart<$t>,
            count: usize,
            out: *mut RmSectionsSection<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths before reads.
            let result = unsafe {
                run_array(out, &["parts", "count", "out"], || {
                    let mut c = Composite::new();
                    for p in array(parts, count, "parts")? {
                        let s = shape_section(p.shape, &p.params)
                            .map_err(|e| fault_of(&e, &["parts", "count", "out"]))?;
                        c.add(&s, p.dx, p.dy, p.angle, p.weight)
                            .map_err(|e| fault_of(&e, &["parts", "count", "out"]))?;
                    }
                    c.section()
                        .map(|s| section_to_c(&s))
                        .map_err(|e| fault_of(&e, &["parts", "count", "out"]))
                })
            };
            finish(result, detail)
        }
    };
}
array_exports!(
    f64,
    rm_sections_polygon,
    rm_sections_polygon_plastic,
    rm_sections_composite
);
array_exports!(
    f32,
    rm_sections_polygon_f32,
    rm_sections_polygon_plastic_f32,
    rm_sections_composite_f32
);
/// Second moments of area in core `Moments` order: `ixx`, `iyy`, `ixy`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsMoments<T> {
    /// The integral of `y^2`.
    pub ixx: T,
    /// The integral of `x^2`.
    pub iyy: T,
    /// The product of inertia, the integral of `x y`.
    pub ixy: T,
}
/// Principal moments in core `Principal` order: `i1`, `i2`, `theta`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsPrincipal<T> {
    /// The larger principal moment.
    pub i1: T,
    /// The smaller principal moment.
    pub i2: T,
    /// The angle from the x axis to the axis of `i1`, in radians.
    pub theta: T,
}
fn moments_to_c<T>(m: Moments<T>) -> RmSectionsMoments<T> {
    RmSectionsMoments {
        ixx: m.ixx,
        iyy: m.iyy,
        ixy: m.ixy,
    }
}
fn principal_to_c<T>(p: Principal<T>) -> RmSectionsPrincipal<T> {
    RmSectionsPrincipal {
        i1: p.i1,
        i2: p.i2,
        theta: p.theta,
    }
}
macro_rules! torsion_scalar {
    ($($f64:ident, $f32:ident, $core:ident($($arg:ident),*));* $(;)?) => {
        $(torsion_scalar!(@one $f64, f64, $core($($arg),*));
        torsion_scalar!(@one $f32, f32, $core($($arg),*));)*
    };
    (@one $name:ident, $t:ty, $core:ident($($arg:ident),*)) => {
        #[doc = concat!("Torsion constant from `torsion::", stringify!($core), "`.")]
        /// # Safety
        /// A non-null `out` must be aligned and writable for one value, with no concurrent access.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)* out: *mut $t, detail: *mut RmSectionsErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            let result = unsafe { run_array(out, &[$(stringify!($arg),)* "out"], || torsion::$core($($arg),*).map_err(|e| fault_of(&e, &[$(stringify!($arg),)* "out"]))) };
            finish(result, detail)
        }
    };
}
torsion_scalar! {
    rm_sections_torsion_circle, rm_sections_torsion_circle_f32, torsion_circle(diameter);
    rm_sections_torsion_hollow_circle, rm_sections_torsion_hollow_circle_f32, torsion_hollow_circle(diameter, thickness);
    rm_sections_torsion_ellipse, rm_sections_torsion_ellipse_f32, torsion_ellipse(width, height);
    rm_sections_torsion_equilateral_triangle, rm_sections_torsion_equilateral_triangle_f32, torsion_equilateral_triangle(side);
    rm_sections_torsion_rectangle, rm_sections_torsion_rectangle_f32, torsion_rectangle(width, height);
}
macro_rules! torsion_segments {
    ($t:ty, $closed:ident, $open:ident) => {
        /// Torsion constant from `torsion::torsion_thin_wall_closed`.
        /// `segments` holds `count` pairs `length, thickness` (`2 * count` values).
        /// # Safety
        /// Non-null `segments` points to that many aligned initialized values, readable for the call.
        /// A non-null `out` is aligned and writable for one value and does not overlap `segments`.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $closed(
            enclosed_area: $t,
            segments: *const $t,
            count: usize,
            out: *mut $t,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; pairs checks null and length before reads.
            let result = unsafe {
                run_array(out, &["enclosed_area", "segments", "count", "out"], || {
                    torsion::torsion_thin_wall_closed(
                        enclosed_area,
                        pairs(segments, count, "segments")?,
                    )
                    .map_err(|e| fault_of(&e, &["enclosed_area", "segments", "count", "out"]))
                })
            };
            finish(result, detail)
        }
        /// Torsion constant from `torsion::torsion_thin_wall_open_approx`.
        /// `segments` holds `count` pairs `length, thickness` (`2 * count` values).
        /// # Safety
        /// Non-null `segments` points to that many aligned initialized values, readable for the call.
        /// A non-null `out` is aligned and writable for one value and does not overlap `segments`.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $open(
            segments: *const $t,
            count: usize,
            out: *mut $t,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; pairs checks null and length before reads.
            let result = unsafe {
                run_array(out, &["segments", "count", "out"], || {
                    torsion::torsion_thin_wall_open_approx(pairs(segments, count, "segments")?)
                        .map_err(|e| fault_of(&e, &["segments", "count", "out"]))
                })
            };
            finish(result, detail)
        }
    };
}
torsion_segments!(
    f64,
    rm_sections_torsion_thin_wall_closed,
    rm_sections_torsion_thin_wall_open_approx
);
torsion_segments!(
    f32,
    rm_sections_torsion_thin_wall_closed_f32,
    rm_sections_torsion_thin_wall_open_approx_f32
);
/// Shear areas and coefficients in core `ShearAreas` order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSectionsShearAreas<T> {
    /// Shear area for a force along the first coordinate.
    pub asy: T,
    /// Shear area for a force along the second coordinate.
    pub asz: T,
    /// Shear coefficient `asy / area`.
    pub ky: T,
    /// Shear coefficient `asz / area`.
    pub kz: T,
}
fn shear_to_c<T>(s: fem::ShearAreas<T>) -> RmSectionsShearAreas<T> {
    RmSectionsShearAreas {
        asy: s.asy,
        asz: s.asz,
        ky: s.ky,
        kz: s.kz,
    }
}
type FemMesh<'a, T> = (&'a [[T; 2]], &'a [[usize; 3]]);
// The caller guarantees the arrays; `pairs` and `array` check null and byte length before reads.
unsafe fn fem_inputs<'a, T>(
    nodes: *const T,
    node_count: usize,
    triangles: *const usize,
    triangle_count: usize,
) -> Result<FemMesh<'a, T>, Fault> {
    // SAFETY: the caller guarantees the node array; `pairs` checks null and length.
    let n = unsafe { pairs(nodes, node_count, "nodes") }?;
    // SAFETY: the caller guarantees the triangle array; `array` checks null and length.
    let t = unsafe { array(triangles.cast::<[usize; 3]>(), triangle_count, "triangles") }?;
    Ok((n, t))
}
const FEM_ARGS: &[&str] = &["nodes", "node_count", "triangles", "triangle_count", "out"];
const SHEAR_ARGS: &[&str] = &[
    "nodes",
    "node_count",
    "triangles",
    "triangle_count",
    "poisson_ratio",
    "out",
];
macro_rules! fem_exports {
    ($t:ty; $($name:ident, $out:ty, $core:ident, $len:ident);* $(;)?) => {
        $(
        #[doc = concat!("Finite-element result from `fem::", stringify!($core), "`.")]
        /// `nodes` holds `node_count` pairs `x, y`; `triangles` holds `triangle_count` triples of node indices.
        /// The work space is allocated inside the call.
        /// # Safety
        /// Non-null `nodes` and `triangles` point to that many aligned initialized values, readable for the call.
        /// A non-null `out` is aligned, writable and disjoint from the inputs.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            nodes: *const $t,
            node_count: usize,
            triangles: *const usize,
            triangle_count: usize,
            out: *mut $out,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths.
            let result = unsafe {
                run_array(out, FEM_ARGS, || {
                    let (n, t) = fem_inputs(nodes, node_count, triangles, triangle_count)?;
                    let mut work = vec![0.0; fem::$len(n.len())];
                    fem::$core(n, t, &mut work).map_err(|e| fault_of(&e, FEM_ARGS))
                })
            };
            finish(result, detail)
        }
        )*
    };
}
macro_rules! shear_exports {
    ($t:ty; $($name:ident, $core:ident);* $(;)?) => {
        $(
        #[doc = concat!("Shear areas from `fem::", stringify!($core), "`.")]
        /// `nodes` holds `node_count` pairs `x, y`; `triangles` holds `triangle_count` triples of node indices.
        /// The work space is allocated inside the call.
        /// # Safety
        /// Non-null `nodes` and `triangles` point to that many aligned initialized values, readable for the call.
        /// A non-null `out` is aligned, writable and disjoint from the inputs.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            nodes: *const $t,
            node_count: usize,
            triangles: *const usize,
            triangle_count: usize,
            poisson_ratio: $t,
            out: *mut RmSectionsShearAreas<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths.
            let result = unsafe {
                run_array(out, SHEAR_ARGS, || {
                    let (n, t) = fem_inputs(nodes, node_count, triangles, triangle_count)?;
                    let mut work = vec![0.0; fem::shear_work_len(n.len())];
                    fem::$core(n, t, poisson_ratio, &mut work)
                        .map(shear_to_c)
                        .map_err(|e| fault_of(&e, SHEAR_ARGS))
                })
            };
            finish(result, detail)
        }
        )*
    };
}
fem_exports! { f64;
    rm_sections_fem_torsion_constant, f64, torsion_constant_fem, fem_work_len;
    rm_sections_fem_warping_constant, f64, warping_constant_fem, fem_work_len;
    rm_sections_fem_shear_centre, [f64; 2], shear_centre_trefftz, fem_work_len;
}
fem_exports! { f32;
    rm_sections_fem_torsion_constant_f32, f32, torsion_constant_fem, fem_work_len;
    rm_sections_fem_warping_constant_f32, f32, warping_constant_fem, fem_work_len;
    rm_sections_fem_shear_centre_f32, [f32; 2], shear_centre_trefftz, fem_work_len;
}
shear_exports! { f64;
    rm_sections_fem_shear_areas_pilkey, shear_areas_pilkey;
    rm_sections_fem_shear_areas_cowper, shear_areas_cowper;
}
shear_exports! { f32;
    rm_sections_fem_shear_areas_pilkey_f32, shear_areas_pilkey;
    rm_sections_fem_shear_areas_cowper_f32, shear_areas_cowper;
}
macro_rules! transform_exports {
    ($t:ty, $shift:ident, $rotate:ident, $principal:ident) => {
        /// Second moments from `transform::shift`.
        /// # Safety
        /// A non-null `out` must be aligned and writable for one moments record, with no concurrent access.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $shift(
            ixx: $t,
            iyy: $t,
            ixy: $t,
            area: $t,
            dx: $t,
            dy: $t,
            out: *mut RmSectionsMoments<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            let result = unsafe {
                run_array(
                    out,
                    &["ixx", "iyy", "ixy", "area", "dx", "dy", "out"],
                    || {
                        Ok(moments_to_c(transform::shift(
                            Moments { ixx, iyy, ixy },
                            area,
                            dx,
                            dy,
                        )))
                    },
                )
            };
            finish(result, detail)
        }
        /// Second moments from `transform::rotate`.
        /// # Safety
        /// A non-null `out` must be aligned and writable for one moments record, with no concurrent access.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rotate(
            ixx: $t,
            iyy: $t,
            ixy: $t,
            angle: $t,
            out: *mut RmSectionsMoments<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            let result = unsafe {
                run_array(out, &["ixx", "iyy", "ixy", "angle", "out"], || {
                    Ok(moments_to_c(transform::rotate(
                        Moments { ixx, iyy, ixy },
                        angle,
                    )))
                })
            };
            finish(result, detail)
        }
        /// Principal moments from `transform::principal`.
        /// # Safety
        /// A non-null `out` must be aligned and writable for one principal record, with no concurrent access.
        /// `detail` is null or aligned and valid for one write, disjoint from all other arguments.
        /// Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $principal(
            ixx: $t,
            iyy: $t,
            ixy: $t,
            out: *mut RmSectionsPrincipal<$t>,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            let result = unsafe {
                run_array(out, &["ixx", "iyy", "ixy", "out"], || {
                    Ok(principal_to_c(transform::principal(Moments {
                        ixx,
                        iyy,
                        ixy,
                    })))
                })
            };
            finish(result, detail)
        }
    };
}
transform_exports!(
    f64,
    rm_sections_shift,
    rm_sections_rotate,
    rm_sections_principal
);
transform_exports!(
    f32,
    rm_sections_shift_f32,
    rm_sections_rotate_f32,
    rm_sections_principal_f32
);
/// Extracts the error kind from a calculation code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns the static kind name of a calculation code, on any thread.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_error_kind_name(code: i32) -> *const c_char {
    rm_sections_status_name(rm_sections_error_kind(code))
}
/// Returns a static zero-terminated status name, or `unknown` for an unrecognized code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_status_name(status: i32) -> *const c_char {
    match status {
        RM_SECTIONS_OK => c"ok",
        RM_SECTIONS_INVALID_INPUT => c"invalid_input",
        RM_SECTIONS_TOO_FEW_VERTICES => c"too_few_vertices",
        RM_SECTIONS_ZERO_AREA => c"zero_area",
        RM_SECTIONS_OUT_OF_RANGE => c"out_of_range",
        RM_SECTIONS_NULL_POINTER => c"null_pointer",
        RM_SECTIONS_PANIC => c"panic",
        RM_SECTIONS_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION_BYTES: [u8; VERSION.len() + 1] = const {
    let mut out = [0; VERSION.len() + 1];
    let mut source = VERSION.as_bytes();
    let mut destination: &mut [u8] = &mut out;
    while let (Some((byte, rest)), Some((slot, remaining))) =
        (source.split_first(), destination.split_first_mut())
    {
        *slot = *byte;
        source = rest;
        destination = remaining;
    }
    out
};
/// Returns the core version as a static zero-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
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
    fn error_detail_layout() {
        type D = RmSectionsErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!(offset_of!(D, code), 0);
        assert_eq!(offset_of!(D, set), 4);
        assert_eq!(offset_of!(D, expected), 8);
        assert_eq!(offset_of!(D, found), 16);
        assert_eq!(offset_of!(D, index), 24);
        assert_eq!(offset_of!(D, expected_value), 32);
        assert_eq!(offset_of!(D, found_value), 40);
        assert_eq!(offset_of!(D, field), 48);
        assert_eq!(offset_of!(D, reason), 80);
        assert!(size_of::<Fault>() < 128);
        assert_eq!(
            [
                RM_SECTIONS_DETAIL_EXPECTED,
                RM_SECTIONS_DETAIL_FOUND,
                RM_SECTIONS_DETAIL_INDEX,
                RM_SECTIONS_DETAIL_EXPECTED_VALUE,
                RM_SECTIONS_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    fn check_text(actual: &[c_char], expected: &str) {
        let bytes: Vec<u8> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap()),
            Ok(expected)
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }
    fn check_detail(
        e: &Error,
        args: &[&str],
        code: i32,
        field: &str,
        reason: &str,
        found: Option<u64>,
    ) {
        let d = fault_of(e, args).detail();
        assert_eq!(d.code, code);
        let (kind, name) = core_error(e);
        assert_eq!(d.code, error_code(kind, name, args));
        assert_eq!(d.set, if found.is_some() { 2 } else { 0 });
        assert_eq!(d.found, found.unwrap_or(0));
        assert_eq!((d.expected, d.index), (0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }
    #[test]
    fn error_detail_core_mapping() {
        let rectangle = &["width", "height", "out"];
        let polygon = &["xy", "count", "out"];
        let composite = &["parts", "count", "out"];
        check_detail(
            &Rectangle::<f64>::new(0.0, 6.0).unwrap_err(),
            rectangle,
            257,
            "width",
            "must be finite and greater than 0",
            None,
        );
        let vertices = [[f64::NAN, 0.0], [1.0, 0.0], [0.0, 1.0]];
        check_detail(
            &polygon::polygon(&vertices).unwrap_err(),
            polygon,
            257,
            "vertices",
            "must be finite",
            None,
        );
        check_detail(
            &Error::InvalidInput {
                name: "dx",
                reason: "must be finite",
            },
            composite,
            257,
            "dx",
            "must be finite",
            None,
        );
        check_detail(
            &shape_section(99, &[0.0_f64; 6]).unwrap_err(),
            composite,
            257,
            "shape",
            "is not a shape number",
            None,
        );
        check_detail(
            &Rectangle::<f64>::new(0.0, 6.0).unwrap_err(),
            composite,
            257,
            "width",
            "must be finite and greater than 0",
            None,
        );
        for count in [0, 2] {
            check_detail(
                &Error::TooFewVertices { count },
                polygon,
                2,
                "",
                "",
                Some(u64::try_from(count).unwrap()),
            );
        }
        check_detail(
            &Error::OutOfRange { name: "ixx" },
            rectangle,
            4,
            "ixx",
            "",
            None,
        );
        check_detail(&Error::ZeroArea, polygon, 3, "", "", None);
    }
    #[test]
    fn error_detail_text_boundaries() {
        for text in [
            "a".repeat(31),
            "a".repeat(32),
            "a".repeat(40),
            format!("{}é", "a".repeat(30)),
        ] {
            let d = Fault {
                code: 1,
                field: "",
                reason: "",
                found: None,
            };
            let mut detail = d.detail();
            copy_text(&mut detail.field, &text);
            let count = if text.is_char_boundary(31) { 31 } else { 30 };
            check_text(&detail.field, text.get(..count).unwrap());
        }
        for length in [127, 128, 140] {
            let text = "b".repeat(length);
            let mut detail = Fault {
                code: 1,
                field: "",
                reason: "",
                found: None,
            }
            .detail();
            copy_text(&mut detail.reason, &text);
            check_text(&detail.reason, text.get(..127).unwrap());
        }
        let text = format!("{}é", "b".repeat(126));
        let mut detail = Fault {
            code: 1,
            field: "",
            reason: "",
            found: None,
        }
        .detail();
        copy_text(&mut detail.reason, &text);
        check_text(&detail.reason, text.get(..126).unwrap());
    }
    macro_rules! detail_calls {
        ($test:ident, $t:ty, $rectangle:ident, $polygon:ident, $composite:ident, $shift:ident) => {
            #[test]
            fn $test() {
                let marker =
                    section_to_c(&Rectangle::<$t>::new(1.0, 1.0).unwrap().section().unwrap());
                let mut out = marker;
                let mut d = fault_of(&Error::TooFewVertices { count: 99 }, &[]).detail();
                let xy: [$t; 4] = [0.0; 4];
                let part = RmSectionsPart {
                    shape: 0,
                    params: [1.0; 6],
                    dx: <$t>::NAN,
                    dy: 0.0,
                    angle: 0.0,
                    weight: 1.0,
                };
                for (case, code, field, reason, found) in [
                    (0, 257, "width", "must be finite and greater than 0", None),
                    (1, 2, "", "", Some(2)),
                    (2, 261, "xy", "the pointer is null", None),
                    (3, 257, "dx", "must be finite", None),
                    (4, 1797, "out", "the pointer is null", None),
                ] {
                    for with_detail in [true, false] {
                        d.field.fill(42);
                        d.reason.fill(42);
                        let detail = if with_detail {
                            &raw mut d
                        } else {
                            core::ptr::null_mut()
                        };
                        // SAFETY: inputs and output are live, disjoint and aligned; nulls are checked.
                        let got = unsafe {
                            match case {
                                0 => $rectangle(0.0, 6.0, &raw mut out, detail),
                                1 => $polygon(xy.as_ptr(), 2, &raw mut out, detail),
                                2 => $polygon(core::ptr::null(), 2, &raw mut out, detail),
                                3 => $composite(&raw const part, 1, &raw mut out, detail),
                                _ => $shift(
                                    1.0,
                                    1.0,
                                    0.0,
                                    1.0,
                                    0.0,
                                    0.0,
                                    core::ptr::null_mut(),
                                    detail,
                                ),
                            }
                        };
                        assert_eq!(got, code);
                        assert_eq!(out, marker);
                        if with_detail {
                            assert_eq!(d.code, code);
                            assert_eq!(d.set, if found.is_some() { 2 } else { 0 });
                            assert_eq!(d.found, found.unwrap_or(0));
                            check_text(&d.field, field);
                            check_text(&d.reason, reason);
                        }
                    }
                }
                // SAFETY: output and detail are live, aligned and disjoint.
                assert_eq!(unsafe { $rectangle(4.0, 6.0, &raw mut out, &raw mut d) }, 0);
                assert_eq!(
                    d,
                    Fault {
                        code: 0,
                        field: "",
                        reason: "",
                        found: None
                    }
                    .detail()
                );
            }
        };
    }
    detail_calls!(
        details_f64,
        f64,
        rm_sections_rectangle,
        rm_sections_polygon,
        rm_sections_composite,
        rm_sections_shift
    );
    detail_calls!(
        details_f32,
        f32,
        rm_sections_rectangle_f32,
        rm_sections_polygon_f32,
        rm_sections_composite_f32,
        rm_sections_shift_f32
    );
    #[test]
    fn panic_detail() {
        let mut out = section_to_c(&Rectangle::new(1.0, 1.0).unwrap().section().unwrap());
        let mut d = fault_of(&Error::ZeroArea, &[]).detail();
        // SAFETY: output is aligned and exclusively writable.
        let result = unsafe { run(&raw mut out, &["out"], || panic!("test panic")) };
        assert_eq!(finish(result, &raw mut d), 6);
        check_text(&d.field, "");
        check_text(&d.reason, "the library had an internal error");
    }
    fn test_code(e: &Error, args: &[&str]) -> i32 {
        let kind = error_status(e);
        let name = if let Error::InvalidInput { name, .. } = e {
            name
        } else {
            &""
        };
        kind + args
            .iter()
            .position(|a| a == name)
            .map_or(0, |p| 256 * (i32::try_from(p).unwrap() + 1))
    }
    macro_rules! bits {
        ($a:expr, $b:expr; $($field:ident),*) => {
            $(assert_eq!($a.$field.to_bits(), $b.$field.to_bits(), stringify!($field));)*
        };
    }
    macro_rules! precision {
        ($test:ident, $t:ty, $rectangle:ident, $polygon:ident; $( $func:ident => $shape:ident::$ctor:ident($($arg:expr),*) );*) => {
            #[test]
            fn $test() {
                $(let expected = section_to_c(&$shape::<$t>::$ctor($($arg),*).unwrap().section().unwrap());
                let mut out = section_to_c(&Rectangle::<$t>::new(1.0, 1.0).unwrap().section().unwrap());
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $func($($arg,)* &mut out, core::ptr::null_mut()) }, 0);
                bits!(out, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);)*
                let marker = section_to_c(&Rectangle::<$t>::new(1.0, 1.0).unwrap().section().unwrap());
                let mut out = marker;
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $rectangle(0.0, 6.0, &mut out, core::ptr::null_mut()) }, 257);
                assert_eq!(out, marker);
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $rectangle(4.0, 0.0, &mut out, core::ptr::null_mut()) }, 513);
                assert_eq!(out, marker);
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $polygon(2, 1.0, &mut out, core::ptr::null_mut()) }, 257);
                assert_eq!(out, marker);
                // SAFETY: null is explicitly accepted and checked before use.
                assert_eq!(unsafe { $rectangle(0.0, 6.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 773);
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $polygon(6, 1.0, &mut out, core::ptr::null_mut()) }, 0);
                assert!(out.zpx.is_nan() && out.zpy.is_nan());
            }
        };
    }
    macro_rules! both_precisions {
        ($( $double:ident, $single:ident => $shape:ident::$ctor:ident($($arg:expr),*) );*) => {
            precision!(shapes_f64, f64, rm_sections_rectangle, rm_sections_regular_polygon;
                $($double => $shape::$ctor($($arg),*));*);
            precision!(shapes_f32, f32, rm_sections_rectangle_f32, rm_sections_regular_polygon_f32;
                $($single => $shape::$ctor($($arg),*));*);
        };
    }
    both_precisions! {
        rm_sections_rectangle, rm_sections_rectangle_f32 => Rectangle::new(4.0, 6.0);
        rm_sections_circle, rm_sections_circle_f32 => Circle::new(2.0);
        rm_sections_hollow_circle, rm_sections_hollow_circle_f32 => HollowCircle::new(1.0, 0.1);
        rm_sections_hollow_rectangle, rm_sections_hollow_rectangle_f32 => HollowRectangle::new(4.0, 6.0, 1.0);
        rm_sections_hollow_rectangle_rounded, rm_sections_hollow_rectangle_rounded_f32 => HollowRectangle::rounded(4.0, 6.0, 1.0, 1.5);
        rm_sections_ellipse, rm_sections_ellipse_f32 => Ellipse::new(2.0, 4.0);
        rm_sections_hollow_ellipse, rm_sections_hollow_ellipse_f32 => HollowEllipse::new(4.0, 2.0, 2.0, 1.0);
        rm_sections_triangle, rm_sections_triangle_f32 => Triangle::new(6.0, 6.0, 3.0);
        rm_sections_trapezoid, rm_sections_trapezoid_f32 => Trapezoid::new(2.0, 2.0, 6.0);
        rm_sections_regular_polygon, rm_sections_regular_polygon_f32 => RegularPolygon::new(6, 1.0);
        rm_sections_circular_sector, rm_sections_circular_sector_f32 => CircularSector::new(1.0, Float::from_f64(core::f64::consts::FRAC_PI_2));
        rm_sections_circular_segment, rm_sections_circular_segment_f32 => CircularSegment::new(1.0, Float::from_f64(core::f64::consts::FRAC_PI_2));
        rm_sections_semicircle, rm_sections_semicircle_f32 => Semicircle::new(2.0);
        rm_sections_i_shape, rm_sections_i_shape_f32 => IShape::new(10.0, 6.0, 1.0, 4.0, 0.5, 0.5);
        rm_sections_i_shape_symmetric, rm_sections_i_shape_symmetric_f32 => IShape::symmetric(10.0, 6.0, 1.0, 0.5);
        rm_sections_i_shape_symmetric_filleted, rm_sections_i_shape_symmetric_filleted_f32 => IShape::symmetric_filleted(10.0, 6.0, 1.0, 0.5, 0.75);
        rm_sections_channel, rm_sections_channel_f32 => Channel::new(10.0, 4.0, 1.0, 1.0);
        rm_sections_tee, rm_sections_tee_f32 => Tee::new(10.0, 4.0, 1.0, 2.0);
        rm_sections_channel_filleted, rm_sections_channel_filleted_f32 => Channel::filleted(10.0, 4.0, 1.0, 1.0, 0.25);
        rm_sections_tee_filleted, rm_sections_tee_filleted_f32 => Tee::filleted(10.0, 4.0, 1.0, 2.0, 0.25);
        rm_sections_angle_filleted, rm_sections_angle_filleted_f32 => Angle::filleted(4.0, 3.0, 1.0, 0.25);
        rm_sections_i_shape_symmetric_tapered, rm_sections_i_shape_symmetric_tapered_f32 => IShape::symmetric_tapered(10.0, 6.0, 1.0, 0.5, 0.1);
        rm_sections_channel_tapered, rm_sections_channel_tapered_f32 => Channel::tapered(10.0, 4.0, 1.0, 1.0, 0.1);
        rm_sections_angle, rm_sections_angle_f32 => Angle::new(4.0, 3.0, 1.0);
        rm_sections_angle_equal, rm_sections_angle_equal_f32 => Angle::equal(3.0, 1.0);
        rm_sections_z_shape, rm_sections_z_shape_f32 => ZShape::new(6.0, 3.0, 1.0, 0.5)
    }
    #[test]
    fn range_codes() {
        let mut out = section_to_c(&Rectangle::new(4.0, 6.0).unwrap().section().unwrap());
        let marker = out;
        // SAFETY: out is a valid writable section.
        let status =
            unsafe { rm_sections_regular_polygon(6, 1e-80, &raw mut out, core::ptr::null_mut()) };
        assert_eq!(status, 4);
        assert_eq!(out, marker);
        assert_eq!(rm_sections_error_kind(513), 1);
    }
    #[test]
    fn names_version_layouts() {
        type D = RmSectionsSection<f64>;
        type F = RmSectionsSection<f32>;
        let names = "ok invalid_input too_few_vertices zero_area out_of_range null_pointer panic unknown_error unknown";
        for (status, name) in [0, 1, 2, 3, 4, 5, 6, 7, 99]
            .into_iter()
            .zip(names.split(' '))
        {
            // SAFETY: status_name returns a static zero-terminated string for every status.
            let actual = unsafe { core::ffi::CStr::from_ptr(rm_sections_status_name(status)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
            for code in [status, status + 256] {
                // SAFETY: the returned kind name is a static C string.
                let actual =
                    unsafe { core::ffi::CStr::from_ptr(rm_sections_error_kind_name(code)) };
                assert_eq!(actual.to_bytes(), name.as_bytes());
            }
        }
        assert_eq!(
            &VERSION_BYTES[..VERSION_BYTES.len() - 1],
            VERSION.as_bytes()
        );
        assert_eq!(VERSION_BYTES[VERSION_BYTES.len() - 1], 0);
        assert_eq!(rm_sections_version(), VERSION_BYTES.as_ptr().cast());
        assert_eq!(size_of::<D>(), 192);
        assert_eq!(offset_of!(D, zpx), 176);
        assert_eq!(offset_of!(D, zpy), 184);
        assert_eq!(size_of::<F>(), 96);
        assert_eq!(offset_of!(F, zpx), 88);
        assert_eq!(offset_of!(F, zpy), 92);
    }
    macro_rules! dispatch {
                    ($t:ty, $number:expr, $shape:ident::$ctor:ident($($arg:expr),*), [$($param:expr),*]) => {{
                        let mut params = [<$t>::NAN; 6];
                        let used: &[$t] = &[$($param),*];
                        params[..used.len()].copy_from_slice(used);
                        let actual = section_to_c(&shape_section($number, &params).unwrap());
                        let expected = section_to_c(&$shape::<$t>::$ctor($($arg),*).unwrap().section().unwrap());
                        bits!(actual, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);
                    }};
                }
    macro_rules! arrays {
        ($test:ident, $t:ty, $polygon:ident, $plastic:ident, $composite:ident, $part_size:expr, $params:expr, $dx:expr, $weight:expr) => {
            mod $test {
            use super::*;
            #[test]
            fn dispatch_matches_core() {
                dispatch!($t, 0, Rectangle::new(4.0, 6.0), [4.0, 6.0]);
                dispatch!($t, 1, Circle::new(2.0), [2.0]);
                dispatch!($t, 2, HollowCircle::new(2.0, 0.1), [2.0, 0.1]);
                dispatch!($t, 3, HollowRectangle::new(4.0, 6.0, 0.1), [4.0, 6.0, 0.1]);
                dispatch!($t, 4, Ellipse::new(2.0, 4.0), [2.0, 4.0]);
                dispatch!($t, 5, HollowEllipse::new(4.0, 2.0, 2.0, 1.0), [4.0, 2.0, 2.0, 1.0]);
                dispatch!($t, 6, Triangle::new(6.0, 6.0, 3.0), [6.0, 6.0, 3.0]);
                dispatch!($t, 7, Trapezoid::new(2.0, 3.0, 6.0), [2.0, 3.0, 6.0]);
                dispatch!($t, 8, RegularPolygon::new(6, 1.0), [6.0, 1.0]);
                dispatch!($t, 9, CircularSector::new(1.0, 0.7), [1.0, 0.7]);
                dispatch!($t, 10, CircularSegment::new(1.0, 0.7), [1.0, 0.7]);
                dispatch!($t, 11, Semicircle::new(2.0), [2.0]);
                dispatch!($t, 12, IShape::new(10.0, 6.0, 1.0, 4.0, 0.5, 0.5), [10.0, 6.0, 1.0, 4.0, 0.5, 0.5]);
                dispatch!($t, 13, IShape::symmetric(10.0, 6.0, 1.0, 0.5), [10.0, 6.0, 1.0, 0.5]);
                dispatch!($t, 14, Channel::new(10.0, 4.0, 1.0, 1.0), [10.0, 4.0, 1.0, 1.0]);
                dispatch!($t, 15, Tee::new(10.0, 4.0, 1.0, 2.0), [10.0, 4.0, 1.0, 2.0]);
                dispatch!($t, 16, Angle::new(4.0, 3.0, 1.0), [4.0, 3.0, 1.0]);
                dispatch!($t, 17, Angle::equal(3.0, 1.0), [3.0, 1.0]);
                dispatch!($t, 18, ZShape::new(6.0, 3.0, 1.0, 0.5), [6.0, 3.0, 1.0, 0.5]);
            }
            #[test]
            fn arrays_and_errors() {
                let vertices: [[$t; 2]; 4] = [[0.0, 0.0], [4.0, 0.0], [4.0, 6.0], [0.0, 6.0]];
                let marker = section_to_c(&Rectangle::<$t>::new(1.0, 1.0).unwrap().section().unwrap());
                let mut out = marker;
                let expected = section_to_c(&polygon::polygon(&vertices).unwrap());
                let mut plastic = RmSectionsPlastic { zpx: 0.0, zpy: 0.0, x_pna: 0.0, y_pna: 0.0 };
                let plastic_marker = plastic;
                let part = RmSectionsPart { shape: 0, params: [4.0, 6.0, 0.0, 0.0, 0.0, 0.0], dx: 0.0, dy: 0.0, angle: 0.0, weight: 1.0 };
                // SAFETY: arrays and outputs are valid, aligned and disjoint; rejected counts and nulls are checked before reads.
                unsafe {
                    assert_eq!($polygon(vertices.as_ptr().cast(), 4, &mut out, core::ptr::null_mut()), 0);
                    bits!(out, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);
                    assert!(out.zpx.is_nan() && out.zpy.is_nan());
                    assert_eq!($plastic(vertices.as_ptr().cast(), 4, &mut plastic, core::ptr::null_mut()), 0);
                    let expected = plastic::polygon_plastic(&vertices).unwrap();
                    bits!(plastic, expected; zpx, zpy, x_pna, y_pna);
                    let outer = RmSectionsPart { params: [2.0, 1.0, 0.0, 0.0, 0.0, 0.0], dx: 4.0, ..part };
                    let hole = RmSectionsPart { shape: 1, params: [0.5, 0.0, 0.0, 0.0, 0.0, 0.0], dx: 4.75, dy: 0.25, weight: -1.0, ..part };
                    for parts in [&[part][..], &[outer, hole][..], &[RmSectionsPart { dx: 2.0, dy: -1.0, angle: 0.3, weight: 2.0, ..part }][..]] {
                        let mut core = Composite::new();
                        for p in parts {
                            let s = if p.shape == 0 { Rectangle::new(p.params[0], p.params[1]).unwrap().section().unwrap() }
                                else { Circle::new(p.params[0]).unwrap().section().unwrap() };
                            core.add(&s, p.dx, p.dy, p.angle, p.weight).unwrap();
                        }
                        assert_eq!($composite(parts.as_ptr(), parts.len(), &mut out, core::ptr::null_mut()), 0);
                        let expected = section_to_c(&core.section().unwrap());
                        bits!(out, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);
                    }
                    out = marker;
                    for (v, n, code, _name) in [
                        (vertices, 2, 2, ""),
                        ([[0.0, 0.0], [1.0, 1.0], [2.0, 2.0], [3.0, 3.0]], 3, 3, ""),
                        ([[<$t>::NAN, 0.0]; 4], 4, 257, "vertices"),
                    ] {
                        assert_eq!($polygon(v.as_ptr().cast(), n, &mut out, core::ptr::null_mut()), code);
                        assert_eq!(out, marker);
                        assert_eq!($plastic(v.as_ptr().cast(), n, &mut plastic, core::ptr::null_mut()), code);
                    }
                    assert_eq!($composite(&part, 0, &mut out, core::ptr::null_mut()), 3);
                    for (bad, _name) in [
                        (RmSectionsPart { shape: 99, ..part }, "shape"),
                        (RmSectionsPart { shape: 8, params: [2.5; 6], ..part }, "sides"),
                        (RmSectionsPart { weight: 0.0, ..part }, "weight"),
                    ] {
                        assert_eq!($composite(&bad, 1, &mut out, core::ptr::null_mut()), 257);
                        assert_eq!(out, marker);
                    }
                    for count in [0, usize::MAX] {
                        assert_eq!($polygon(core::ptr::null(), count, &mut out, core::ptr::null_mut()), 261);
                        assert_eq!($plastic(core::ptr::null(), count, &mut plastic, core::ptr::null_mut()), 261);
                        assert_eq!($composite(core::ptr::null(), count, &mut out, core::ptr::null_mut()), 261);
                    }
                    assert_eq!($polygon(core::ptr::null(), usize::MAX, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($plastic(core::ptr::null(), usize::MAX, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($composite(core::ptr::null(), usize::MAX, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($polygon(vertices.as_ptr().cast(), usize::MAX, &mut out, core::ptr::null_mut()), 257);
                    assert_eq!($plastic(vertices.as_ptr().cast(), usize::MAX, &mut plastic, core::ptr::null_mut()), 257);
                    assert_eq!($composite(&part, usize::MAX, &mut out, core::ptr::null_mut()), 257);
                    assert_eq!(out, marker);
                    plastic = plastic_marker;
                    assert_eq!($plastic(vertices.as_ptr().cast(), 2, &mut plastic, core::ptr::null_mut()), 2);
                    assert_eq!(plastic, plastic_marker);
                }
            }
            #[test]
            fn layouts_and_sides() {
                assert_eq!(size_of::<RmSectionsPlastic<$t>>(), 4 * size_of::<$t>());
                assert_eq!(size_of::<RmSectionsPart<$t>>(), $part_size);
                assert_eq!(offset_of!(RmSectionsPart<$t>, params), $params);
                assert_eq!(offset_of!(RmSectionsPart<$t>, dx), $dx);
                assert_eq!(offset_of!(RmSectionsPart<$t>, weight), $weight);
                for sides in [<$t>::NAN, <$t>::INFINITY, -1.0, 2.5, <$t>::powi(2.0, 32)] {
                    assert_eq!(shape_section(8, &[sides; 6]), Err(Error::InvalidInput { name: "sides", reason: "must be a whole number" }));
                }
                assert!(matches!(shape_section(8, &[<$t>::default(); 6]), Err(Error::InvalidInput { name: "sides", .. })));
                assert!(shape_section(0, &[4.0, 6.0, <$t>::NAN, <$t>::NAN, <$t>::NAN, <$t>::NAN]).is_ok());
            }
            }
        };
    }
    arrays!(
        arrays_f64,
        f64,
        rm_sections_polygon,
        rm_sections_polygon_plastic,
        rm_sections_composite,
        88,
        8,
        56,
        80
    );
    arrays!(
        arrays_f32,
        f32,
        rm_sections_polygon_f32,
        rm_sections_polygon_plastic_f32,
        rm_sections_composite_f32,
        44,
        4,
        28,
        40
    );
    macro_rules! torsion_transform {
        ($test:ident, $t:ty, $circle:ident, $hollow:ident, $ellipse:ident, $tri:ident, $rect:ident, $closed:ident, $open:ident, $shift:ident, $rotate:ident, $principal:ident) => {
            mod $test {
            use super::*;
            #[test]
            fn values_match_core() {
                let marker: $t = 7.0;
                let mut j = marker;
                let one: [[$t; 2]; 1] = [[8.0, 0.01]];
                let four: [[$t; 2]; 4] = [[2.0, 0.1], [3.0, 0.2], [2.0, 0.1], [3.0, 0.2]];
                let open_segs: [[$t; 2]; 2] = [[2.0, 0.01], [1.0, 0.02]];
                let mut moments = RmSectionsMoments { ixx: marker, iyy: marker, ixy: marker };
                let mut axes = RmSectionsPrincipal { i1: marker, i2: marker, theta: marker };
                // SAFETY: outputs are valid and writable, and disjoint from the segment arrays.
                unsafe {
                    let expected = torsion::torsion_circle::<$t>(1.0).unwrap();
                    assert_eq!($circle(1.0, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_hollow_circle::<$t>(100.0, 5.0).unwrap();
                    assert_eq!($hollow(100.0, 5.0, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_ellipse::<$t>(4.0, 2.0).unwrap();
                    assert_eq!($ellipse(4.0, 2.0, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_equilateral_triangle::<$t>(3.0).unwrap();
                    assert_eq!($tri(3.0, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_rectangle::<$t>(4.0, 6.0).unwrap();
                    assert_eq!($rect(4.0, 6.0, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_thin_wall_closed(4.0, &one).unwrap();
                    assert_eq!($closed(4.0, one.as_ptr().cast(), 1, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_thin_wall_closed(6.0, &four).unwrap();
                    assert_eq!($closed(6.0, four.as_ptr().cast(), 4, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_thin_wall_open_approx(&open_segs).unwrap();
                    assert_eq!($open(open_segs.as_ptr().cast(), 2, &mut j, core::ptr::null_mut()), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let shifted = transform::shift::<$t>(
                        Moments { ixx: 2.0 / 12.0, iyy: 8.0 / 12.0, ixy: 0.0 },
                        2.0,
                        0.0,
                        3.0,
                    );
                    assert_eq!($shift(2.0 / 12.0, 8.0 / 12.0, 0.0, 2.0, 0.0, 3.0, &mut moments, core::ptr::null_mut()), 0);
                    bits!(moments, shifted; ixx, iyy, ixy);
                    let turned = transform::rotate::<$t>(Moments { ixx: 4.0, iyy: 1.0, ixy: 0.5 }, 0.3);
                    assert_eq!($rotate(4.0, 1.0, 0.5, 0.3, &mut moments, core::ptr::null_mut()), 0);
                    bits!(moments, turned; ixx, iyy, ixy);
                    let princ = transform::principal::<$t>(Moments { ixx: 4.0, iyy: 1.0, ixy: 0.5 });
                    assert_eq!($principal(4.0, 1.0, 0.5, &mut axes, core::ptr::null_mut()), 0);
                    bits!(axes, princ; i1, i2, theta);
                }
            }
            #[test]
            fn errors_and_layouts() {
                let marker: $t = 7.0;
                let mut j = marker;
                let mut axes = RmSectionsPrincipal { i1: marker, i2: marker, theta: marker };
                // SAFETY: j is a valid writable value.
                assert_eq!(unsafe { $circle(0.0, &mut j, core::ptr::null_mut()) }, 257);
                assert_eq!(j.to_bits(), marker.to_bits());
                if size_of::<$t>() == 8 {
                    let tiny: $t = 1e-80;
                    j = marker;
                    match torsion::torsion_rectangle::<$t>(tiny, tiny) {
                        Ok(v) => {
                            // SAFETY: j is a valid writable value.
                            assert_eq!(unsafe { $rect(tiny, tiny, &mut j, core::ptr::null_mut()) }, 0);
                            assert_eq!(j.to_bits(), v.to_bits());
                        }
                        Err(e) => {
                            // SAFETY: j is a valid writable value.
                            assert_eq!(unsafe { $rect(tiny, tiny, &mut j, core::ptr::null_mut()) }, test_code(&e, &["width", "height", "out"]));
                            assert_eq!(j.to_bits(), marker.to_bits());
                        }
                    }
                }
                j = marker;
                let dummy: $t = 1.0;
                let bad: [[$t; 2]; 1] = [[1.0, -1.0]];
                // SAFETY: null is checked before a read; dummy and bad are aligned; j and axes are writable.
                unsafe {
                    for count in [0usize, 1] {
                        assert_eq!($closed(4.0, core::ptr::null(), count, &mut j, core::ptr::null_mut()), 517);
                        assert_eq!(j.to_bits(), marker.to_bits());
                        assert_eq!($open(core::ptr::null(), count, &mut j, core::ptr::null_mut()), 261);
                        assert_eq!(j.to_bits(), marker.to_bits());
                    }
                    let e = torsion::torsion_thin_wall_closed::<$t>(4.0, &[]).unwrap_err();
                    assert_eq!($closed(4.0, &dummy, 0, &mut j, core::ptr::null_mut()), test_code(&e, &["enclosed_area", "segments", "count", "out"]));
                    assert_eq!(j.to_bits(), marker.to_bits());
                    let e = torsion::torsion_thin_wall_open_approx(&bad).unwrap_err();
                    assert_eq!($open(bad.as_ptr().cast(), 1, &mut j, core::ptr::null_mut()), test_code(&e, &["segments", "count", "out"]));
                    assert_eq!(j.to_bits(), marker.to_bits());
                    assert_eq!($circle(1.0, core::ptr::null_mut(), core::ptr::null_mut()), 517);
                    assert_eq!($hollow(100.0, 5.0, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($ellipse(4.0, 2.0, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($tri(3.0, core::ptr::null_mut(), core::ptr::null_mut()), 517);
                    assert_eq!($rect(4.0, 6.0, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($closed(4.0, core::ptr::null(), 1, core::ptr::null_mut(), core::ptr::null_mut()), 1029);
                    assert_eq!($open(core::ptr::null(), 1, core::ptr::null_mut(), core::ptr::null_mut()), 773);
                    assert_eq!($shift(2.0 / 12.0, 8.0 / 12.0, 0.0, 2.0, 0.0, 3.0, core::ptr::null_mut(), core::ptr::null_mut()), 1797);
                    assert_eq!($rotate(4.0, 1.0, 0.5, 0.3, core::ptr::null_mut(), core::ptr::null_mut()), 1285);
                    assert_eq!($principal(4.0, 1.0, 0.5, core::ptr::null_mut(), core::ptr::null_mut()), 1029);
                    assert_eq!($principal(4.0, 1.0, 0.5, &mut axes, core::ptr::null_mut()), 0);
                }
                let princ = transform::principal::<$t>(Moments { ixx: 4.0, iyy: 1.0, ixy: 0.5 });
                bits!(axes, princ; i1, i2, theta);
                assert_eq!(size_of::<RmSectionsMoments<f64>>(), 24);
                assert_eq!(size_of::<RmSectionsPrincipal<f64>>(), 24);
                assert_eq!(size_of::<RmSectionsMoments<f32>>(), 12);
                assert_eq!(size_of::<RmSectionsPrincipal<f32>>(), 12);
                assert_eq!(offset_of!(RmSectionsMoments<$t>, ixx), 0);
                assert_eq!(offset_of!(RmSectionsMoments<$t>, iyy), size_of::<$t>());
                assert_eq!(offset_of!(RmSectionsMoments<$t>, ixy), 2 * size_of::<$t>());
                assert_eq!(offset_of!(RmSectionsPrincipal<$t>, i1), 0);
                assert_eq!(offset_of!(RmSectionsPrincipal<$t>, i2), size_of::<$t>());
                assert_eq!(offset_of!(RmSectionsPrincipal<$t>, theta), 2 * size_of::<$t>());
            }
            }
        };
    }
    torsion_transform!(
        torsion_transform_f64,
        f64,
        rm_sections_torsion_circle,
        rm_sections_torsion_hollow_circle,
        rm_sections_torsion_ellipse,
        rm_sections_torsion_equilateral_triangle,
        rm_sections_torsion_rectangle,
        rm_sections_torsion_thin_wall_closed,
        rm_sections_torsion_thin_wall_open_approx,
        rm_sections_shift,
        rm_sections_rotate,
        rm_sections_principal
    );
    torsion_transform!(
        torsion_transform_f32,
        f32,
        rm_sections_torsion_circle_f32,
        rm_sections_torsion_hollow_circle_f32,
        rm_sections_torsion_ellipse_f32,
        rm_sections_torsion_equilateral_triangle_f32,
        rm_sections_torsion_rectangle_f32,
        rm_sections_torsion_thin_wall_closed_f32,
        rm_sections_torsion_thin_wall_open_approx_f32,
        rm_sections_shift_f32,
        rm_sections_rotate_f32,
        rm_sections_principal_f32
    );
}
