//! C interface for section properties, with status codes and a calling-thread error record.
#![expect(
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::must_use_candidate,
    clippy::std_instead_of_core,
    unused_qualifications,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#![cfg_attr(
    not(test),
    expect(
        clippy::wildcard_imports,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]
#![cfg_attr(
    test,
    expect(
        trivial_numeric_casts,
        clippy::borrow_as_ptr,
        clippy::undocumented_unsafe_blocks,
        clippy::items_after_statements,
        clippy::too_many_lines,
        clippy::lossy_float_literal,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]

use core::ffi::c_char;
use ricemath_sections::*;
use std::cell::Cell;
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
const EMPTY: RmSectionsError = RmSectionsError {
    count: 0,
    status: 0,
    name: [0; 28],
    reason: [0; 80],
};
std::thread_local! { static LAST: Cell<RmSectionsError> = const { Cell::new(EMPTY) }; }
/// Returns the C status of a core error, including future variants.
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_SECTIONS_INVALID_INPUT,
        Error::TooFewVertices { .. } => RM_SECTIONS_TOO_FEW_VERTICES,
        Error::ZeroArea => RM_SECTIONS_ZERO_AREA,
        Error::OutOfRange { .. } => RM_SECTIONS_OUT_OF_RANGE,
        _ => RM_SECTIONS_UNKNOWN_ERROR,
    }
}
fn text<const N: usize>(out: &mut [c_char; N], value: &str) {
    for (dst, src) in out[..N - 1].iter_mut().zip(value.bytes()) {
        *dst = src as c_char;
    }
}
/// Converts a core error to the C record without changing the calling-thread record.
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
fn null_error(name: &str) -> RmSectionsError {
    let mut r = RmSectionsError {
        status: RM_SECTIONS_NULL_POINTER,
        ..EMPTY
    };
    text(&mut r.name, name);
    r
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
    f: impl FnOnce() -> Result<Section<T>, Error>,
) -> i32 {
    let record = if out.is_null() {
        null_error("out")
    } else {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(Ok(s)) => {
                // SAFETY: caller provides a valid aligned writable section, checked non-null above.
                unsafe {
                    out.write(section_to_c(&s));
                }
                EMPTY
            }
            Ok(Err(e)) => error_record(&e),
            Err(_) => RmSectionsError {
                status: RM_SECTIONS_PANIC,
                ..EMPTY
            },
        }
    };
    LAST.set(record);
    record.status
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: shape!(@type $kind, $t),)* out: *mut RmSectionsSection<$t>) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            unsafe { run(out, || $shape:: $ctor($($arg),*)?.section()) }
        }
    };
}
shape! { rm_sections_rectangle, rm_sections_rectangle_f32, Rectangle::new(width: T, height: T) }
shape! { rm_sections_circle, rm_sections_circle_f32, Circle::new(diameter: T) }
shape! { rm_sections_hollow_circle, rm_sections_hollow_circle_f32, HollowCircle::new(diameter: T, thickness: T) }
shape! { rm_sections_hollow_rectangle, rm_sections_hollow_rectangle_f32, HollowRectangle::new(width: T, height: T, thickness: T) }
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
shape! { rm_sections_channel, rm_sections_channel_f32, Channel::new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
shape! { rm_sections_tee, rm_sections_tee_f32, Tee::new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
shape! { rm_sections_angle, rm_sections_angle_f32, Angle::new(leg_x: T, leg_y: T, thickness: T) }
shape! { rm_sections_angle_equal, rm_sections_angle_equal_f32, Angle::equal(leg: T, thickness: T) }
shape! { rm_sections_z_shape, rm_sections_z_shape_f32, ZShape::new(depth: T, flange_width: T, flange_thickness: T, web_thickness: T) }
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
                    let sides = params[0].to_f64();
                    if !sides.is_finite() || !(0.0..=4294967295.0).contains(&sides) || sides != f64::from(sides as u32) {
                        return Err(Error::InvalidInput { name: "sides", reason: "must be a whole number" });
                    }
                    RegularPolygon::new(sides as u32, params[1])?.section()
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
unsafe fn array<'a, T>(
    ptr: *const T,
    count: usize,
    name: &'static str,
) -> Result<&'a [T], RmSectionsError> {
    if ptr.is_null() {
        return Err(null_error(name));
    }
    if count > isize::MAX as usize / core::mem::size_of::<T>() {
        return Err(error_record(&Error::InvalidInput {
            name,
            reason: "is too long",
        }));
    }
    // SAFETY: caller guarantees alignment, initialized elements and lifetime; null and byte length were checked.
    Ok(unsafe { core::slice::from_raw_parts(ptr, count) })
}
unsafe fn pairs<'a, T>(
    xy: *const T,
    count: usize,
    name: &'static str,
) -> Result<&'a [[T; 2]], RmSectionsError> {
    // SAFETY: caller provides count pairs; [T; 2] has the alignment of T. array checks null and total byte length.
    unsafe { array(xy.cast::<[T; 2]>(), count, name) }
}
unsafe fn run_array<C>(out: *mut C, f: impl FnOnce() -> Result<C, RmSectionsError>) -> i32 {
    let record = if out.is_null() {
        null_error("out")
    } else {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(Ok(value)) => {
                // SAFETY: caller guarantees a valid aligned output disjoint from the input arrays.
                unsafe {
                    out.write(value);
                }
                EMPTY
            }
            Ok(Err(record)) => record,
            Err(_) => RmSectionsError {
                status: RM_SECTIONS_PANIC,
                ..EMPTY
            },
        }
    };
    LAST.set(record);
    record.status
}
macro_rules! array_exports {
    ($t:ty, $polygon:ident, $plastic:ident, $composite:ident) => {
        /// Polygon properties from `count` coordinate pairs (`2 * count` values).
        /// # Safety
        /// Non-null `xy` points to that many aligned initialized values, readable for the call.
        /// Non-null `out` is aligned and writable for one section and does not overlap `xy`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $polygon(
            xy: *const $t,
            count: usize,
            out: *mut RmSectionsSection<$t>,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths before reads.
            unsafe {
                run_array(out, || {
                    polygon::polygon(pairs(xy, count, "xy")?)
                        .map(|s| section_to_c(&s))
                        .map_err(|e| error_record(&e))
                })
            }
        }
        /// Plastic properties from `count` coordinate pairs (`2 * count` values).
        /// # Safety
        /// Non-null `xy` points to that many aligned initialized values, readable for the call.
        /// Non-null `out` is aligned and writable for one plastic result and does not overlap `xy`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $plastic(
            xy: *const $t,
            count: usize,
            out: *mut RmSectionsPlastic<$t>,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths before reads.
            unsafe {
                run_array(out, || {
                    plastic::polygon_plastic(pairs(xy, count, "xy")?)
                        .map(|p| RmSectionsPlastic {
                            zpx: p.zpx,
                            zpy: p.zpy,
                            x_pna: p.x_pna,
                            y_pna: p.y_pna,
                        })
                        .map_err(|e| error_record(&e))
                })
            }
        }
        /// Composite properties from `count` part records, accumulated in order.
        /// # Safety
        /// Non-null `parts` points to `count` aligned initialized part records, readable for the call.
        /// Non-null `out` is aligned and writable for one section and does not overlap `parts`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $composite(
            parts: *const RmSectionsPart<$t>,
            count: usize,
            out: *mut RmSectionsSection<$t>,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; helpers check nulls and lengths before reads.
            unsafe {
                run_array(out, || {
                    let mut c = Composite::new();
                    for p in array(parts, count, "parts")? {
                        let s = shape_section(p.shape, &p.params).map_err(|e| error_record(&e))?;
                        c.add(&s, p.dx, p.dy, p.angle, p.weight)
                            .map_err(|e| error_record(&e))?;
                    }
                    c.section()
                        .map(|s| section_to_c(&s))
                        .map_err(|e| error_record(&e))
                })
            }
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)* out: *mut $t) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            unsafe { run_array(out, || torsion::$core($($arg),*).map_err(|e| error_record(&e))) }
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $closed(
            enclosed_area: $t,
            segments: *const $t,
            count: usize,
            out: *mut $t,
        ) -> i32 {
            // SAFETY: caller guarantees the arrays and output; pairs checks null and length before reads.
            unsafe {
                run_array(out, || {
                    torsion::torsion_thin_wall_closed(
                        enclosed_area,
                        pairs(segments, count, "segments")?,
                    )
                    .map_err(|e| error_record(&e))
                })
            }
        }
        /// Torsion constant from `torsion::torsion_thin_wall_open_approx`.
        /// `segments` holds `count` pairs `length, thickness` (`2 * count` values).
        /// # Safety
        /// Non-null `segments` points to that many aligned initialized values, readable for the call.
        /// A non-null `out` is aligned and writable for one value and does not overlap `segments`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $open(segments: *const $t, count: usize, out: *mut $t) -> i32 {
            // SAFETY: caller guarantees the arrays and output; pairs checks null and length before reads.
            unsafe {
                run_array(out, || {
                    torsion::torsion_thin_wall_open_approx(pairs(segments, count, "segments")?)
                        .map_err(|e| error_record(&e))
                })
            }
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
macro_rules! transform_exports {
    ($t:ty, $shift:ident, $rotate:ident, $principal:ident) => {
        /// Second moments from `transform::shift`.
        /// # Safety
        /// A non-null `out` must be aligned and writable for one moments record, with no concurrent access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $shift(
            ixx: $t,
            iyy: $t,
            ixy: $t,
            area: $t,
            dx: $t,
            dy: $t,
            out: *mut RmSectionsMoments<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            unsafe {
                run_array(out, || {
                    Ok(moments_to_c(transform::shift(
                        Moments { ixx, iyy, ixy },
                        area,
                        dx,
                        dy,
                    )))
                })
            }
        }
        /// Second moments from `transform::rotate`.
        /// # Safety
        /// A non-null `out` must be aligned and writable for one moments record, with no concurrent access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rotate(
            ixx: $t,
            iyy: $t,
            ixy: $t,
            angle: $t,
            out: *mut RmSectionsMoments<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            unsafe {
                run_array(out, || {
                    Ok(moments_to_c(transform::rotate(
                        Moments { ixx, iyy, ixy },
                        angle,
                    )))
                })
            }
        }
        /// Principal moments from `transform::principal`.
        /// # Safety
        /// A non-null `out` must be aligned and writable for one principal record, with no concurrent access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $principal(
            ixx: $t,
            iyy: $t,
            ixy: $t,
            out: *mut RmSectionsPrincipal<$t>,
        ) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            unsafe {
                run_array(out, || {
                    Ok(principal_to_c(transform::principal(Moments {
                        ixx,
                        iyy,
                        ixy,
                    })))
                })
            }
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
/// Copies the calling-thread error without changing it. Null returns status 5.
/// # Safety
/// A non-null `out` must be aligned and writable for one error record, with no concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sections_last_error(out: *mut RmSectionsError) -> i32 {
    if out.is_null() {
        return RM_SECTIONS_NULL_POINTER;
    }
    // SAFETY: caller guarantees a writable aligned record; null was checked above.
    unsafe {
        out.write(LAST.get());
    }
    RM_SECTIONS_OK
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
static VERSION_BYTES: [u8; ricemath_sections::VERSION.len() + 1] = const {
    let mut out = [0; ricemath_sections::VERSION.len() + 1];
    let mut i = 0;
    while i < ricemath_sections::VERSION.len() {
        out[i] = ricemath_sections::VERSION.as_bytes()[i];
        i += 1;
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
    fn last() -> RmSectionsError {
        let mut record = EMPTY;
        // SAFETY: record is a valid writable error record.
        assert_eq!(unsafe { rm_sections_last_error(&mut record) }, 0);
        record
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
                assert_eq!(unsafe { $func($($arg,)* &mut out) }, 0);
                bits!(out, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);
                assert_eq!(last(), EMPTY);)*
                let marker = section_to_c(&Rectangle::<$t>::new(1.0, 1.0).unwrap().section().unwrap());
                let mut out = marker;
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $rectangle(0.0, 6.0, &mut out) }, 1);
                assert_eq!(out, marker);
                let e = Rectangle::<$t>::new(0.0, 6.0).unwrap_err();
                assert_eq!(last(), error_record(&e));
                assert_eq!(last().name, error_record(&Error::InvalidInput { name: "width", reason: "" }).name);
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $polygon(2, 1.0, &mut out) }, 1);
                assert_eq!(last(), error_record(&RegularPolygon::<$t>::new(2, 1.0).unwrap_err()));
                assert_eq!(out, marker);
                // SAFETY: null is explicitly accepted and checked before use.
                assert_eq!(unsafe { $rectangle(0.0, 6.0, core::ptr::null_mut()) }, 5);
                assert_eq!(last(), null_error("out"));
                // SAFETY: null is explicitly accepted; last_error must preserve LAST.
                assert_eq!(unsafe { rm_sections_last_error(core::ptr::null_mut()) }, 5);
                assert_eq!(last(), null_error("out"));
                // SAFETY: out is a valid writable section.
                assert_eq!(unsafe { $polygon(6, 1.0, &mut out) }, 0);
                assert!(out.zpx.is_nan() && out.zpy.is_nan());
                assert_eq!(last(), EMPTY);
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
        rm_sections_channel, rm_sections_channel_f32 => Channel::new(10.0, 4.0, 1.0, 1.0);
        rm_sections_tee, rm_sections_tee_f32 => Tee::new(10.0, 4.0, 1.0, 2.0);
        rm_sections_angle, rm_sections_angle_f32 => Angle::new(4.0, 3.0, 1.0);
        rm_sections_angle_equal, rm_sections_angle_equal_f32 => Angle::equal(3.0, 1.0);
        rm_sections_z_shape, rm_sections_z_shape_f32 => ZShape::new(6.0, 3.0, 1.0, 0.5)
    }
    #[test]
    fn range_and_records() {
        let mut out = section_to_c(&Rectangle::new(4.0, 6.0).unwrap().section().unwrap());
        let marker = out;
        // SAFETY: out is a valid writable section.
        assert_eq!(
            unsafe { rm_sections_regular_polygon(6, 1e-80, &mut out) },
            4
        );
        assert_eq!(out, marker);
        let e = RegularPolygon::new(6, 1e-80)
            .unwrap()
            .section()
            .unwrap_err();
        assert_eq!(last(), error_record(&e));
        assert_eq!(error_status(&Error::TooFewVertices { count: 2 }), 2);
        assert_eq!(error_record(&Error::TooFewVertices { count: 2 }).count, 2);
        assert_eq!(error_record(&Error::ZeroArea).status, 3);
        let e = error_record(&Error::InvalidInput {
            name: "abcdefghijklmnopqrstuvwxyz012345",
            reason: "x",
        });
        assert_eq!(e.name[27], 0);
        assert_eq!(e.reason[0], b'x' as c_char);
        let mut reason = [0; 80];
        text(
            &mut reason,
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        );
        assert_eq!(reason[78], b'x' as c_char);
        assert_eq!(reason[79], 0);
    }
    #[test]
    fn names_version_layouts() {
        let names = "ok invalid_input too_few_vertices zero_area out_of_range null_pointer panic unknown_error unknown";
        for (status, name) in [0, 1, 2, 3, 4, 5, 6, 7, 99]
            .into_iter()
            .zip(names.split(' '))
        {
            // SAFETY: status_name returns a static zero-terminated string for every status.
            let actual = unsafe { std::ffi::CStr::from_ptr(rm_sections_status_name(status)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
        assert_eq!(
            &VERSION_BYTES[..VERSION_BYTES.len() - 1],
            ricemath_sections::VERSION.as_bytes()
        );
        assert_eq!(VERSION_BYTES[VERSION_BYTES.len() - 1], 0);
        assert_eq!(rm_sections_version(), VERSION_BYTES.as_ptr().cast());
        assert_eq!(size_of::<RmSectionsError>(), 120);
        assert_eq!(offset_of!(RmSectionsError, count), 0);
        assert_eq!(offset_of!(RmSectionsError, status), 8);
        assert_eq!(offset_of!(RmSectionsError, name), 12);
        assert_eq!(offset_of!(RmSectionsError, reason), 40);
        type D = RmSectionsSection<f64>;
        type F = RmSectionsSection<f32>;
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
            #[test]
            fn $test() {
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
                let vertices: [[$t; 2]; 4] = [[0.0, 0.0], [4.0, 0.0], [4.0, 6.0], [0.0, 6.0]];
                let marker = section_to_c(&Rectangle::<$t>::new(1.0, 1.0).unwrap().section().unwrap());
                let mut out = marker;
                let expected = section_to_c(&polygon::polygon(&vertices).unwrap());
                let mut plastic = RmSectionsPlastic { zpx: 0.0, zpy: 0.0, x_pna: 0.0, y_pna: 0.0 };
                let plastic_marker = plastic;
                let part = RmSectionsPart { shape: 0, params: [4.0, 6.0, 0.0, 0.0, 0.0, 0.0], dx: 0.0, dy: 0.0, angle: 0.0, weight: 1.0 };
                // SAFETY: arrays and outputs are valid, aligned and disjoint; rejected counts and nulls are checked before reads.
                unsafe {
                    assert_eq!($polygon(vertices.as_ptr().cast(), 4, &mut out), 0);
                    bits!(out, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);
                    assert!(out.zpx.is_nan() && out.zpy.is_nan());
                    assert_eq!(last(), EMPTY);
                    assert_eq!($plastic(vertices.as_ptr().cast(), 4, &mut plastic), 0);
                    let expected = plastic::polygon_plastic(&vertices).unwrap();
                    bits!(plastic, expected; zpx, zpy, x_pna, y_pna);
                    assert_eq!(last(), EMPTY);
                    let outer = RmSectionsPart { params: [2.0, 1.0, 0.0, 0.0, 0.0, 0.0], dx: 4.0, ..part };
                    let hole = RmSectionsPart { shape: 1, params: [0.5, 0.0, 0.0, 0.0, 0.0, 0.0], dx: 4.75, dy: 0.25, weight: -1.0, ..part };
                    for parts in [&[part][..], &[outer, hole][..], &[RmSectionsPart { dx: 2.0, dy: -1.0, angle: 0.3, weight: 2.0, ..part }][..]] {
                        let mut core = Composite::new();
                        for p in parts {
                            let s = if p.shape == 0 { Rectangle::new(p.params[0], p.params[1]).unwrap().section().unwrap() }
                                else { Circle::new(p.params[0]).unwrap().section().unwrap() };
                            core.add(&s, p.dx, p.dy, p.angle, p.weight).unwrap();
                        }
                        assert_eq!($composite(parts.as_ptr(), parts.len(), &mut out), 0);
                        let expected = section_to_c(&core.section().unwrap());
                        bits!(out, expected; area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy);
                        assert_eq!(last(), EMPTY);
                    }
                    out = marker;
                    for (v, n, code, name) in [
                        (vertices, 2, 2, ""),
                        ([[0.0, 0.0], [1.0, 1.0], [2.0, 2.0], [3.0, 3.0]], 3, 3, ""),
                        ([[<$t>::NAN, 0.0]; 4], 4, 1, "vertices"),
                    ] {
                        assert_eq!($polygon(v.as_ptr().cast(), n, &mut out), code);
                        assert_eq!(last().count, if n == 2 { 2 } else { 0 });
                        let mut expected_name = [0; 28]; text(&mut expected_name, name);
                        assert_eq!(last().name, expected_name);
                        assert_eq!(out, marker);
                        assert_eq!($plastic(v.as_ptr().cast(), n, &mut plastic), code);
                    }
                    assert_eq!($composite(&part, 0, &mut out), 3);
                    for (bad, name) in [
                        (RmSectionsPart { shape: 19, ..part }, "shape"),
                        (RmSectionsPart { shape: 8, params: [2.5; 6], ..part }, "sides"),
                        (RmSectionsPart { weight: 0.0, ..part }, "weight"),
                    ] {
                        assert_eq!($composite(&bad, 1, &mut out), 1);
                        let mut expected_name = [0; 28]; text(&mut expected_name, name);
                        assert_eq!(last().name, expected_name);
                        assert_eq!(out, marker);
                    }
                    for count in [0, usize::MAX] {
                        assert_eq!($polygon(core::ptr::null(), count, &mut out), 5);
                        assert_eq!(last(), null_error("xy"));
                        assert_eq!($plastic(core::ptr::null(), count, &mut plastic), 5);
                        assert_eq!(last(), null_error("xy"));
                        assert_eq!($composite(core::ptr::null(), count, &mut out), 5);
                        assert_eq!(last(), null_error("parts"));
                    }
                    assert_eq!($polygon(core::ptr::null(), usize::MAX, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($plastic(core::ptr::null(), usize::MAX, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($composite(core::ptr::null(), usize::MAX, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($polygon(vertices.as_ptr().cast(), usize::MAX, &mut out), 1);
                    assert_eq!(last(), error_record(&Error::InvalidInput { name: "xy", reason: "is too long" }));
                    assert_eq!($plastic(vertices.as_ptr().cast(), usize::MAX, &mut plastic), 1);
                    assert_eq!(last(), error_record(&Error::InvalidInput { name: "xy", reason: "is too long" }));
                    assert_eq!($composite(&part, usize::MAX, &mut out), 1);
                    assert_eq!(last(), error_record(&Error::InvalidInput { name: "parts", reason: "is too long" }));
                    assert_eq!(out, marker);
                    plastic = plastic_marker;
                    assert_eq!($plastic(vertices.as_ptr().cast(), 2, &mut plastic), 2);
                    assert_eq!(plastic, plastic_marker);
                }
                assert_eq!(size_of::<RmSectionsPlastic<$t>>(), 4 * size_of::<$t>());
                assert_eq!(size_of::<RmSectionsPart<$t>>(), $part_size);
                assert_eq!(offset_of!(RmSectionsPart<$t>, params), $params);
                assert_eq!(offset_of!(RmSectionsPart<$t>, dx), $dx);
                assert_eq!(offset_of!(RmSectionsPart<$t>, weight), $weight);
                for sides in [<$t>::NAN, <$t>::INFINITY, -1.0, 2.5, 4294967296.0] {
                    assert_eq!(shape_section(8, &[sides; 6]), Err(Error::InvalidInput { name: "sides", reason: "must be a whole number" }));
                }
                assert!(matches!(shape_section(8, &[0.0 as $t; 6]), Err(Error::InvalidInput { name: "sides", .. })));
                assert!(shape_section(0, &[4.0 as $t, 6.0, <$t>::NAN, <$t>::NAN, <$t>::NAN, <$t>::NAN]).is_ok());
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
            #[test]
            fn $test() {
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
                    assert_eq!($circle(1.0, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_hollow_circle::<$t>(100.0, 5.0).unwrap();
                    assert_eq!($hollow(100.0, 5.0, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_ellipse::<$t>(4.0, 2.0).unwrap();
                    assert_eq!($ellipse(4.0, 2.0, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_equilateral_triangle::<$t>(3.0).unwrap();
                    assert_eq!($tri(3.0, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_rectangle::<$t>(4.0, 6.0).unwrap();
                    assert_eq!($rect(4.0, 6.0, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_thin_wall_closed(4.0, &one).unwrap();
                    assert_eq!($closed(4.0, one.as_ptr().cast(), 1, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_thin_wall_closed(6.0, &four).unwrap();
                    assert_eq!($closed(6.0, four.as_ptr().cast(), 4, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let expected = torsion::torsion_thin_wall_open_approx(&open_segs).unwrap();
                    assert_eq!($open(open_segs.as_ptr().cast(), 2, &mut j), 0);
                    assert_eq!(j.to_bits(), expected.to_bits());
                    let shifted = transform::shift::<$t>(
                        Moments { ixx: 2.0 / 12.0, iyy: 8.0 / 12.0, ixy: 0.0 },
                        2.0,
                        0.0,
                        3.0,
                    );
                    assert_eq!($shift(2.0 / 12.0, 8.0 / 12.0, 0.0, 2.0, 0.0, 3.0, &mut moments), 0);
                    bits!(moments, shifted; ixx, iyy, ixy);
                    let turned = transform::rotate::<$t>(Moments { ixx: 4.0, iyy: 1.0, ixy: 0.5 }, 0.3);
                    assert_eq!($rotate(4.0, 1.0, 0.5, 0.3, &mut moments), 0);
                    bits!(moments, turned; ixx, iyy, ixy);
                    let princ = transform::principal::<$t>(Moments { ixx: 4.0, iyy: 1.0, ixy: 0.5 });
                    assert_eq!($principal(4.0, 1.0, 0.5, &mut axes), 0);
                    bits!(axes, princ; i1, i2, theta);
                }
                assert_eq!(last(), EMPTY);
                j = marker;
                let e = torsion::torsion_circle::<$t>(0.0).unwrap_err();
                // SAFETY: j is a valid writable value.
                assert_eq!(unsafe { $circle(0.0, &mut j) }, 1);
                assert_eq!(j.to_bits(), marker.to_bits());
                assert_eq!(last(), error_record(&e));
                if size_of::<$t>() == 8 {
                    let tiny: $t = 1e-80;
                    j = marker;
                    match torsion::torsion_rectangle::<$t>(tiny, tiny) {
                        Ok(v) => {
                            // SAFETY: j is a valid writable value.
                            assert_eq!(unsafe { $rect(tiny, tiny, &mut j) }, 0);
                            assert_eq!(j.to_bits(), v.to_bits());
                            assert_eq!(last(), EMPTY);
                        }
                        Err(e) => {
                            // SAFETY: j is a valid writable value.
                            assert_eq!(unsafe { $rect(tiny, tiny, &mut j) }, error_status(&e));
                            assert_eq!(j.to_bits(), marker.to_bits());
                            assert_eq!(last(), error_record(&e));
                        }
                    }
                }
                j = marker;
                let dummy: $t = 1.0;
                let bad: [[$t; 2]; 1] = [[1.0, -1.0]];
                // SAFETY: null is checked before a read; dummy and bad are aligned; j and axes are writable.
                unsafe {
                    for count in [0usize, 1] {
                        assert_eq!($closed(4.0, core::ptr::null(), count, &mut j), 5);
                        assert_eq!(last(), null_error("segments"));
                        assert_eq!(j.to_bits(), marker.to_bits());
                        assert_eq!($open(core::ptr::null(), count, &mut j), 5);
                        assert_eq!(last(), null_error("segments"));
                        assert_eq!(j.to_bits(), marker.to_bits());
                    }
                    let e = torsion::torsion_thin_wall_closed::<$t>(4.0, &[]).unwrap_err();
                    assert_eq!($closed(4.0, &dummy, 0, &mut j), error_status(&e));
                    assert_eq!(j.to_bits(), marker.to_bits());
                    assert_eq!(last(), error_record(&e));
                    let e = torsion::torsion_thin_wall_open_approx(&bad).unwrap_err();
                    assert_eq!($open(bad.as_ptr().cast(), 1, &mut j), error_status(&e));
                    assert_eq!(j.to_bits(), marker.to_bits());
                    assert_eq!(last(), error_record(&e));
                    assert_eq!($circle(1.0, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($hollow(100.0, 5.0, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($ellipse(4.0, 2.0, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($tri(3.0, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($rect(4.0, 6.0, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($closed(4.0, core::ptr::null(), 1, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($open(core::ptr::null(), 1, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($shift(2.0 / 12.0, 8.0 / 12.0, 0.0, 2.0, 0.0, 3.0, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($rotate(4.0, 1.0, 0.5, 0.3, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($principal(4.0, 1.0, 0.5, core::ptr::null_mut()), 5);
                    assert_eq!(last(), null_error("out"));
                    assert_eq!($principal(4.0, 1.0, 0.5, &mut axes), 0);
                }
                assert_eq!(last().status, 0);
                assert_eq!(last(), EMPTY);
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
