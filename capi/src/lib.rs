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
    precision!(shapes_f64, f64, rm_sections_rectangle, rm_sections_regular_polygon;
        rm_sections_rectangle => Rectangle::new(4.0, 6.0);
        rm_sections_circle => Circle::new(2.0);
        rm_sections_hollow_circle => HollowCircle::new(1.0, 0.1);
        rm_sections_hollow_rectangle => HollowRectangle::new(4.0, 6.0, 1.0);
        rm_sections_ellipse => Ellipse::new(2.0, 4.0);
        rm_sections_hollow_ellipse => HollowEllipse::new(4.0, 2.0, 2.0, 1.0);
        rm_sections_triangle => Triangle::new(6.0, 6.0, 3.0);
        rm_sections_trapezoid => Trapezoid::new(2.0, 2.0, 6.0);
        rm_sections_regular_polygon => RegularPolygon::new(6, 1.0);
        rm_sections_circular_sector => CircularSector::new(1.0, core::f64::consts::FRAC_PI_2);
        rm_sections_circular_segment => CircularSegment::new(1.0, core::f64::consts::FRAC_PI_2);
        rm_sections_semicircle => Semicircle::new(2.0);
        rm_sections_i_shape => IShape::new(10.0, 6.0, 1.0, 4.0, 0.5, 0.5);
        rm_sections_i_shape_symmetric => IShape::symmetric(10.0, 6.0, 1.0, 0.5);
        rm_sections_channel => Channel::new(10.0, 4.0, 1.0, 1.0);
        rm_sections_tee => Tee::new(10.0, 4.0, 1.0, 2.0);
        rm_sections_angle => Angle::new(4.0, 3.0, 1.0);
        rm_sections_angle_equal => Angle::equal(3.0, 1.0);
        rm_sections_z_shape => ZShape::new(6.0, 3.0, 1.0, 0.5));
    precision!(shapes_f32, f32, rm_sections_rectangle_f32, rm_sections_regular_polygon_f32;
        rm_sections_rectangle_f32 => Rectangle::new(4.0, 6.0);
        rm_sections_circle_f32 => Circle::new(2.0);
        rm_sections_hollow_circle_f32 => HollowCircle::new(1.0, 0.1);
        rm_sections_hollow_rectangle_f32 => HollowRectangle::new(4.0, 6.0, 1.0);
        rm_sections_ellipse_f32 => Ellipse::new(2.0, 4.0);
        rm_sections_hollow_ellipse_f32 => HollowEllipse::new(4.0, 2.0, 2.0, 1.0);
        rm_sections_triangle_f32 => Triangle::new(6.0, 6.0, 3.0);
        rm_sections_trapezoid_f32 => Trapezoid::new(2.0, 2.0, 6.0);
        rm_sections_regular_polygon_f32 => RegularPolygon::new(6, 1.0);
        rm_sections_circular_sector_f32 => CircularSector::new(1.0, core::f32::consts::FRAC_PI_2);
        rm_sections_circular_segment_f32 => CircularSegment::new(1.0, core::f32::consts::FRAC_PI_2);
        rm_sections_semicircle_f32 => Semicircle::new(2.0);
        rm_sections_i_shape_f32 => IShape::new(10.0, 6.0, 1.0, 4.0, 0.5, 0.5);
        rm_sections_i_shape_symmetric_f32 => IShape::symmetric(10.0, 6.0, 1.0, 0.5);
        rm_sections_channel_f32 => Channel::new(10.0, 4.0, 1.0, 1.0);
        rm_sections_tee_f32 => Tee::new(10.0, 4.0, 1.0, 2.0);
        rm_sections_angle_f32 => Angle::new(4.0, 3.0, 1.0);
        rm_sections_angle_equal_f32 => Angle::equal(3.0, 1.0);
        rm_sections_z_shape_f32 => ZShape::new(6.0, 3.0, 1.0, 0.5));
    #[test]
    fn range_and_records() {
        let mut out = section_to_c(&Rectangle::new(4.0, 6.0).unwrap().section().unwrap());
        let marker = out;
        // SAFETY: out is a valid writable section.
        assert_eq!(unsafe { rm_sections_regular_polygon(6, 1e-80, &mut out) }, 4);
        assert_eq!(out, marker);
        assert_eq!(last(), error_record(&RegularPolygon::new(6, 1e-80).unwrap().section().unwrap_err()));
        assert_eq!(error_status(&Error::TooFewVertices { count: 2 }), 2);
        assert_eq!(error_record(&Error::TooFewVertices { count: 2 }).count, 2);
        assert_eq!(error_record(&Error::ZeroArea).status, 3);
        let e = error_record(&Error::InvalidInput { name: "abcdefghijklmnopqrstuvwxyz012345", reason: "x" });
        assert_eq!(e.name[27], 0);
        assert_eq!(e.reason[0], b'x' as c_char);
        let mut reason = [0; 80];
        text(&mut reason, "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");
        assert_eq!(reason[78], b'x' as c_char);
        assert_eq!(reason[79], 0);
    }
    #[test]
    fn names_version_layouts() {
        let names = [c"ok", c"invalid_input", c"too_few_vertices", c"zero_area", c"out_of_range", c"null_pointer", c"panic", c"unknown_error", c"unknown"];
        for (status, name) in [0, 1, 2, 3, 4, 5, 6, 7, 99].into_iter().zip(names) {
            assert_eq!(rm_sections_status_name(status), name.as_ptr());
        }
        assert_eq!(&VERSION_BYTES[..VERSION_BYTES.len() - 1], ricemath_sections::VERSION.as_bytes());
        assert_eq!(VERSION_BYTES[VERSION_BYTES.len() - 1], 0);
        assert_eq!(rm_sections_version(), VERSION_BYTES.as_ptr().cast());
        assert_eq!(size_of::<RmSectionsError>(), 120);
        assert_eq!((offset_of!(RmSectionsError, count), offset_of!(RmSectionsError, status), offset_of!(RmSectionsError, name), offset_of!(RmSectionsError, reason)), (0, 8, 12, 40));
        assert_eq!((size_of::<RmSectionsSection<f64>>(), offset_of!(RmSectionsSection<f64>, zpx), offset_of!(RmSectionsSection<f64>, zpy)), (192, 176, 184));
        assert_eq!((size_of::<RmSectionsSection<f32>>(), offset_of!(RmSectionsSection<f32>, zpx), offset_of!(RmSectionsSection<f32>, zpy)), (96, 88, 92));
    }
}
