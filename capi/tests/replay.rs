//! Replay section fixture inputs through the core and the exported C boundary.

#[cfg(test)]
mod tests {

    use core::time::Duration;
    use ricemath_sections::{Error, Float, Section, Shape};
    use ricemath_sections_capi::{
        RM_SECTIONS_SHAPE_RECTANGLE, RmSectionsError, RmSectionsPart, RmSectionsSection,
        error_record, error_status, rm_sections_last_error, section_to_c,
    };
    use std::{collections::BTreeMap, time::Instant};

    trait Replay: Float {
        fn bits(self) -> u64;
        fn call(
            item: &str,
            p: &[Self],
            out: &mut RmSectionsSection<Self>,
        ) -> (Result<Section<Self>, Error>, i32);
    }

    fn sides<T: Float>(value: T) -> u32 {
        // Match `to_f64() as u32`: truncate, saturate, and map NaN to zero.
        // Parsing the bounded integer avoids a new cast-lint exception.
        value
            .to_f64()
            .clamp(0.0, f64::from(u32::MAX))
            .trunc()
            .to_string()
            .parse()
            .unwrap_or(0)
    }

    macro_rules! shape_replay {
    ($p:ident; $($item:literal => $module:ident::$shape:ident::$ctor:ident
        ($($arg:expr),*) => $c64:ident, $c32:ident;)*) => {
        shape_replay!(@impl f64, $p; $($item => $module::$shape::$ctor($($arg),*) => $c64;)*);
        shape_replay!(@impl f32, $p; $($item => $module::$shape::$ctor($($arg),*) => $c32;)*);
    };
    (@impl $t:ident, $p:ident; $($item:literal => $module:ident::$shape:ident::$ctor:ident
        ($($arg:expr),*) => $c:ident;)*) => {
        impl Replay for $t {
            fn bits(self) -> u64 { u64::from(self.to_bits()) }
            fn call(item: &str, $p: &[Self], out: &mut RmSectionsSection<Self>)
                -> (Result<Section<Self>, Error>, i32) {
                match item {
                    $($item => {
                        let core = ricemath_sections::$module::$shape::$ctor($($arg),*)
                            .and_then(|s| s.section());
                        // SAFETY: out is a live, aligned, exclusively borrowed section.
                        let status = unsafe { ricemath_sections_capi::$c($($arg,)* out) };
                        (core, status)
                    },)*
                    "polygon" => {
                        let xy: Vec<_> = $p.chunks_exact(2).map(|q| [q[0], q[1]]).collect();
                        let core = ricemath_sections::polygon::polygon(&xy);
                        // SAFETY: p is live and aligned, even when empty; out is disjoint.
                        let status = unsafe { polygon_export!($t, $p, out) };
                        (core, status)
                    }
                    "composite" => {
                        let core = composite($p);
                        let parts: Vec<_> = $p.chunks_exact(6).map(|q| RmSectionsPart {
                            shape: RM_SECTIONS_SHAPE_RECTANGLE,
                            params: [q[0], q[1], 0.0, 0.0, 0.0, 0.0],
                            dx: q[2], dy: q[3], angle: q[4], weight: q[5],
                        }).collect();
                        // SAFETY: parts is live and aligned, even when empty; out is disjoint.
                        let status = unsafe { composite_export!($t, parts, out) };
                        (core, status)
                    }
                    _ => panic!("unknown fixture item {item}"),
                }
            }
        }
    };
}

    macro_rules! polygon_export {
        (f64, $p:ident, $out:ident) => {
            ricemath_sections_capi::rm_sections_polygon($p.as_ptr(), $p.len() / 2, $out)
        };
        (f32, $p:ident, $out:ident) => {
            ricemath_sections_capi::rm_sections_polygon_f32($p.as_ptr(), $p.len() / 2, $out)
        };
    }
    macro_rules! composite_export {
        (f64, $p:ident, $out:ident) => {
            ricemath_sections_capi::rm_sections_composite($p.as_ptr(), $p.len(), $out)
        };
        (f32, $p:ident, $out:ident) => {
            ricemath_sections_capi::rm_sections_composite_f32($p.as_ptr(), $p.len(), $out)
        };
    }

    shape_replay!(p;
        "rectangle" => basic::Rectangle::new(p[0], p[1]) => rm_sections_rectangle, rm_sections_rectangle_f32;
        "circle" => basic::Circle::new(p[0]) => rm_sections_circle, rm_sections_circle_f32;
        "hollow_circle" => basic::HollowCircle::new(p[0], p[1]) => rm_sections_hollow_circle, rm_sections_hollow_circle_f32;
        "hollow_rectangle" => hollow_box_ellipse::HollowRectangle::new(p[0], p[1], p[2]) => rm_sections_hollow_rectangle, rm_sections_hollow_rectangle_f32;
        "ellipse" => hollow_box_ellipse::Ellipse::new(p[0], p[1]) => rm_sections_ellipse, rm_sections_ellipse_f32;
        "hollow_ellipse" => hollow_box_ellipse::HollowEllipse::new(p[0], p[1], p[2], p[3]) => rm_sections_hollow_ellipse, rm_sections_hollow_ellipse_f32;
        "triangle" => straight::Triangle::new(p[0], p[1], p[2]) => rm_sections_triangle, rm_sections_triangle_f32;
        "trapezoid" => straight::Trapezoid::new(p[0], p[1], p[2]) => rm_sections_trapezoid, rm_sections_trapezoid_f32;
        "regular_polygon" => straight::RegularPolygon::new(sides(p[0]), p[1]) => rm_sections_regular_polygon, rm_sections_regular_polygon_f32;
        "circular_sector" => circular::CircularSector::new(p[0], p[1]) => rm_sections_circular_sector, rm_sections_circular_sector_f32;
        "circular_segment" => segment::CircularSegment::new(p[0], p[1]) => rm_sections_circular_segment, rm_sections_circular_segment_f32;
        "semicircle" => circular::Semicircle::new(p[0]) => rm_sections_semicircle, rm_sections_semicircle_f32;
        "i_shape" => i_shape::IShape::new(p[0], p[1], p[2], p[3], p[4], p[5]) => rm_sections_i_shape, rm_sections_i_shape_f32;
        "i_shape_symmetric" => i_shape::IShape::symmetric(p[0], p[1], p[2], p[3]) => rm_sections_i_shape_symmetric, rm_sections_i_shape_symmetric_f32;
        "channel" => channel_tee::Channel::new(p[0], p[1], p[2], p[3]) => rm_sections_channel, rm_sections_channel_f32;
        "tee" => channel_tee::Tee::new(p[0], p[1], p[2], p[3]) => rm_sections_tee, rm_sections_tee_f32;
        "angle" => angle_z::Angle::new(p[0], p[1], p[2]) => rm_sections_angle, rm_sections_angle_f32;
        "angle_equal" => angle_z::Angle::equal(p[0], p[1]) => rm_sections_angle_equal, rm_sections_angle_equal_f32;
        "z_shape" => angle_z::ZShape::new(p[0], p[1], p[2], p[3]) => rm_sections_z_shape, rm_sections_z_shape_f32;
    );

    fn composite<T: Float>(p: &[T]) -> Result<Section<T>, Error> {
        let mut c = ricemath_sections::composite::Composite::new();
        for q in p.chunks_exact(6) {
            c.add(
                &ricemath_sections::basic::Rectangle::new(q[0], q[1])?.section()?,
                q[2],
                q[3],
                q[4],
                q[5],
            )?;
        }
        c.section()
    }

    // One field list defines both the marker and the bit comparison, including optional moduli.
    macro_rules! section_fields {
    ($($field:ident),*) => {
        fn marker<T: Float>() -> RmSectionsSection<T> {
            RmSectionsSection { $($field: T::from_f64(-123.25),)* }
        }
        fn differences<T: Replay>(got: &RmSectionsSection<T>, want: &RmSectionsSection<T>)
            -> Vec<&'static str> {
            let mut fields = Vec::new();
            $(if got.$field.bits() != want.$field.bits() { fields.push(stringify!($field)); })*
            fields
        }
    };
}
    section_fields!(
        area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right,
        c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
    );

    fn compare<T: Replay>(
        core: Result<Section<T>, Error>,
        status: i32,
        out: &RmSectionsSection<T>,
    ) -> Vec<String> {
        let mut failures = Vec::new();
        let (want_status, want) = match &core {
            Ok(s) => (0, section_to_c(s)),
            Err(e) => (error_status(e), marker()),
        };
        if status != want_status {
            failures.push(format!("status {status}, expected {want_status}"));
        }
        for field in differences(out, &want) {
            failures.push(format!("{field} bits differ"));
        }
        if let Err(e) = core {
            let mut record = RmSectionsError {
                count: 0,
                status: -1,
                name: [0; 28],
                reason: [0; 80],
            };
            // SAFETY: record is a live, aligned, exclusively borrowed error record.
            unsafe {
                rm_sections_last_error(&raw mut record);
            }
            if record != error_record(&e) {
                failures.push(format!(
                    "error record {record:?}, expected {:?}",
                    error_record(&e)
                ));
            }
        }
        failures
    }

    fn replay<T: Replay>(file: &str, text: &str, expected_errors: usize) {
        let start = Instant::now();
        let mut rows = 0;
        let mut errors = 0;
        let mut items = BTreeMap::new();
        let mut failures = Vec::new();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let mut fields = line.split('\t');
            let item = fields.next().expect("item");
            if item == "item" {
                continue;
            }
            let case = fields.next().expect("case");
            let params = fields.next().expect("params");
            let p: Vec<T> = if params == "-" {
                Vec::new()
            } else {
                params
                    .split(',')
                    .map(|v| T::from_f64(v.parse::<f64>().expect("numeric input")))
                    .collect()
            };
            let mut out = marker();
            let (core, status) = T::call(item, &p, &mut out);
            errors += usize::from(core.is_err());
            rows += 1;
            *items.entry(item).or_insert(0_usize) += 1;
            for failure in compare(core, status, &out) {
                failures.push(format!("{file} {item} {case}: {failure}"));
            }
        }
        let elapsed = start.elapsed();
        eprintln!(
            "{file}: {rows} replayed rows, {errors} errors, {} items, {elapsed:?}",
            items.len()
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert_eq!(rows, 541, "{file}: row count");
        assert_eq!(items.len(), 21, "{file}: item coverage");
        assert_eq!(
            errors, expected_errors,
            "{file}: core and fixture error counts disagree"
        );
        assert!(
            elapsed < Duration::from_secs(60),
            "{file}: replay exceeds one minute"
        );
    }

    #[test]
    fn sections_replay_f64() {
        replay::<f64>(
            "sections.tsv",
            include_str!("../../tests/fixtures/sections.tsv"),
            288,
        );
    }

    #[test]
    fn sections_replay_f32() {
        replay::<f32>(
            "sections_f32.tsv",
            include_str!("../../tests/fixtures/sections_f32.tsv"),
            330,
        );
    }
}
