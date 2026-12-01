//! C interface for section properties, with status codes and a calling-thread error record.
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
    macro_rules! arrays {
        ($test:ident, $t:ty, $polygon:ident, $plastic:ident, $composite:ident, $part_size:expr, $params:expr, $dx:expr, $weight:expr) => {
            #[test]
            fn $test() {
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
                    for parts in [&[part][..], &[outer, hole][..]] {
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
    arrays!(arrays_f64, f64, rm_sections_polygon, rm_sections_polygon_plastic, rm_sections_composite, 88, 8, 56, 80);
    arrays!(arrays_f32, f32, rm_sections_polygon_f32, rm_sections_polygon_plastic_f32, rm_sections_composite_f32, 44, 4, 28, 40);

}
