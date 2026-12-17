//! Replay section fixture inputs through the core and the exported C boundary.

#[cfg(test)]
mod tests {

    use core::time::Duration;
    use ricemath_sections::{Error, Float, Section, Shape};
    use ricemath_sections_capi::{
        RM_SECTIONS_SHAPE_RECTANGLE, RmSectionsErrorDetail, RmSectionsPart, RmSectionsSection,
        fault_of, section_to_c,
    };
    use std::{collections::BTreeMap, time::Instant};

    trait Replay: Float {
        fn bits(self) -> u64;
        fn call(
            item: &str,
            p: &[Self],
            out: &mut RmSectionsSection<Self>,
            detail: *mut RmSectionsErrorDetail,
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
            fn call(item: &str, $p: &[Self], out: &mut RmSectionsSection<Self>, detail: *mut RmSectionsErrorDetail)
                -> (Result<Section<Self>, Error>, i32) {
                match item {
                    $($item => {
                        let core = ricemath_sections::$module::$shape::$ctor($($arg),*)
                            .and_then(|s| s.section());
                        // SAFETY: out is a live, aligned, exclusively borrowed section.
                        let status = unsafe { ricemath_sections_capi::$c($($arg,)* out, detail) };
                        (core, status)
                    },)*
                    "polygon" => {
                        let xy: Vec<_> = $p.chunks_exact(2).map(|q| [q[0], q[1]]).collect();
                        let core = ricemath_sections::polygon::polygon(&xy);
                        // SAFETY: p is live and aligned, even when empty; out is disjoint.
                        let status = unsafe { polygon_export!($t, $p, out, detail) };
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
                        let status = unsafe { composite_export!($t, parts, out, detail) };
                        (core, status)
                    }
                    _ => panic!("unknown fixture item {item}"),
                }
            }
        }
    };
}

    macro_rules! polygon_export {
        (f64, $p:ident, $out:ident, $detail:ident) => {
            ricemath_sections_capi::rm_sections_polygon($p.as_ptr(), $p.len() / 2, $out, $detail)
        };
        (f32, $p:ident, $out:ident, $detail:ident) => {
            ricemath_sections_capi::rm_sections_polygon_f32(
                $p.as_ptr(),
                $p.len() / 2,
                $out,
                $detail,
            )
        };
    }
    macro_rules! composite_export {
        (f64, $p:ident, $out:ident, $detail:ident) => {
            ricemath_sections_capi::rm_sections_composite($p.as_ptr(), $p.len(), $out, $detail)
        };
        (f32, $p:ident, $out:ident, $detail:ident) => {
            ricemath_sections_capi::rm_sections_composite_f32($p.as_ptr(), $p.len(), $out, $detail)
        };
    }

    shape_replay!(p;
        "rectangle" => basic::Rectangle::new(p[0], p[1]) => rm_sections_rectangle, rm_sections_rectangle_f32;
        "circle" => basic::Circle::new(p[0]) => rm_sections_circle, rm_sections_circle_f32;
        "hollow_circle" => basic::HollowCircle::new(p[0], p[1]) => rm_sections_hollow_circle, rm_sections_hollow_circle_f32;
        "hollow_rectangle" => hollow_box_ellipse::HollowRectangle::new(p[0], p[1], p[2]) => rm_sections_hollow_rectangle, rm_sections_hollow_rectangle_f32;
        "hollow_rectangle_rounded" => hollow_box_ellipse::HollowRectangle::rounded(p[0], p[1], p[2], p[3]) => rm_sections_hollow_rectangle_rounded, rm_sections_hollow_rectangle_rounded_f32;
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
        "i_shape_symmetric_filleted" => i_shape::IShape::symmetric_filleted(p[0], p[1], p[2], p[3], p[4]) => rm_sections_i_shape_symmetric_filleted, rm_sections_i_shape_symmetric_filleted_f32;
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
        item: &str,
        core: Result<Section<T>, Error>,
        status: i32,
        out: &RmSectionsSection<T>,
    ) -> Vec<String> {
        let mut failures = Vec::new();
        let (want_status, want) = match &core {
            Ok(s) => (0, section_to_c(s)),
            Err(e) => (expected_code(item, e), marker()),
        };
        if status != want_status {
            failures.push(format!("status {status}, expected {want_status}"));
        }
        for field in differences(out, &want) {
            failures.push(format!("{field} bits differ"));
        }
        failures
    }

    fn arguments(item: &str) -> &str {
        match item {
            "rectangle" | "ellipse" | "torsion_ellipse" | "torsion_rectangle" => "width height out",
            "circle" | "semicircle" | "torsion_circle" => "diameter out",
            "hollow_circle" | "torsion_hollow_circle" => "diameter thickness out",
            "hollow_rectangle" => "width height thickness out",
            "hollow_ellipse" => "width height inner_width inner_height out",
            "triangle" => "base height apex_offset out",
            "trapezoid" => "bottom_width top_width height out",
            "regular_polygon" => "sides circumradius out",
            "circular_sector" | "circular_segment" => "radius half_angle out",
            "i_shape" => {
                "depth top_width top_thickness bottom_width bottom_thickness web_thickness out"
            }
            "i_shape_symmetric_filleted" => {
                "depth flange_width flange_thickness web_thickness root_radius out"
            }
            "hollow_rectangle_rounded" => "width height thickness outer_radius out",
            "i_shape_symmetric" | "channel" | "tee" | "z_shape" => {
                "depth flange_width flange_thickness web_thickness out"
            }
            "angle" => "leg_x leg_y thickness out",
            "angle_equal" => "leg thickness out",
            "polygon" | "polygon_plastic" => "xy count out",
            "composite" => "parts count out",
            "torsion_equilateral_triangle" => "side out",
            "torsion_thin_wall_closed" => "enclosed_area segments count out",
            "torsion_thin_wall_open_approx" => "segments count out",
            "shift" => "ixx iyy ixy area dx dy out",
            "rotate" => "ixx iyy ixy angle out",
            "principal" => "ixx iyy ixy out",
            _ => panic!("missing argument list for {item}"),
        }
    }

    fn expected_code(item: &str, e: &Error) -> i32 {
        let (kind, name) = match e {
            Error::InvalidInput { name, .. } => (1, *name),
            Error::TooFewVertices { .. } => (2, ""),
            Error::ZeroArea => (3, ""),
            Error::OutOfRange { .. } => (4, ""),
            _ => (7, ""),
        };
        let args = arguments(item);
        let name = match (item, name) {
            ("polygon" | "polygon_plastic", "vertices") => "xy",
            ("composite", _) if kind == 1 => "parts",
            _ => name,
        };
        kind + args
            .split_whitespace()
            .position(|a| a == name)
            .map_or(0, |p| 256 * (i32::try_from(p).unwrap() + 1))
    }

    fn detail_marker() -> RmSectionsErrorDetail {
        let mut d = fault_of(&Error::TooFewVertices { count: 99 }, &[]).detail();
        d.field.fill(42);
        d.reason.fill(42);
        d
    }
    fn check_diagnostics<T>(item: &str, core: &Result<T, Error>, d: RmSectionsErrorDetail) {
        let args: Vec<_> = arguments(item).split_whitespace().collect();
        let mut want = fault_of(&Error::ZeroArea, &[]).detail();
        want.code = 0;
        if let Err(e) = core {
            want = fault_of(e, &args).detail();
        }
        assert_eq!(d, want, "{item}");
    }

    // The input rule of both replays: "-" is the empty list.
    fn inputs<T: Float>(params: &str) -> Vec<T> {
        if params == "-" {
            Vec::new()
        } else {
            params
                .split(',')
                .map(|v| T::from_f64(v.parse::<f64>().expect("numeric input")))
                .collect()
        }
    }

    // Core values and C values of one torsion or plastic call, with the C status.
    type Values<T> = (Result<Vec<T>, Error>, i32, Vec<T>);

    trait ReplayValues: Replay {
        fn values(
            item: &str,
            p: &[Self],
            marker: Self,
            detail: *mut RmSectionsErrorDetail,
        ) -> Values<Self>;
    }

    macro_rules! value_replay {
        ($t:ident, $circle:ident, $hollow:ident, $ellipse:ident, $triangle:ident,
            $rectangle:ident, $closed:ident, $open:ident, $plastic:ident) => {
            impl ReplayValues for $t {
                fn values(
                    item: &str,
                    p: &[Self],
                    marker: Self,
                    detail: *mut RmSectionsErrorDetail,
                ) -> Values<Self> {
                    use ricemath_sections::torsion;
                    use ricemath_sections_capi as c;
                    let pairs = |q: &[Self]| -> Vec<[Self; 2]> {
                        q.chunks_exact(2).map(|v| [v[0], v[1]]).collect()
                    };
                    if item == "polygon_plastic" {
                        let want = ricemath_sections::plastic::polygon_plastic(&pairs(p))
                            .map(|r| vec![r.zpx, r.zpy, r.x_pna, r.y_pna]);
                        let mut out = c::RmSectionsPlastic {
                            zpx: marker,
                            zpy: marker,
                            x_pna: marker,
                            y_pna: marker,
                        };
                        // SAFETY: p is live and aligned, even when empty; out is disjoint.
                        let status =
                            // SAFETY: p and out are live and disjoint; detail is valid or null.
                            unsafe { c::$plastic(p.as_ptr(), p.len() / 2, &raw mut out, detail) };
                        return (want, status, vec![out.zpx, out.zpy, out.x_pna, out.y_pna]);
                    }
                    let mut out = marker;
                    let o = &raw mut out;
                    let (want, status) = match item {
                        "torsion_circle" => {
                            // SAFETY: o points to a live, aligned, exclusively borrowed value.
                            let status = unsafe { c::$circle(p[0], o, detail) };
                            (torsion::torsion_circle(p[0]), status)
                        }
                        "torsion_hollow_circle" => {
                            // SAFETY: o points to a live, aligned, exclusively borrowed value.
                            let status = unsafe { c::$hollow(p[0], p[1], o, detail) };
                            (torsion::torsion_hollow_circle(p[0], p[1]), status)
                        }
                        "torsion_ellipse" => {
                            // SAFETY: o points to a live, aligned, exclusively borrowed value.
                            let status = unsafe { c::$ellipse(p[0], p[1], o, detail) };
                            (torsion::torsion_ellipse(p[0], p[1]), status)
                        }
                        "torsion_equilateral_triangle" => {
                            // SAFETY: o points to a live, aligned, exclusively borrowed value.
                            let status = unsafe { c::$triangle(p[0], o, detail) };
                            (torsion::torsion_equilateral_triangle(p[0]), status)
                        }
                        "torsion_rectangle" => {
                            // SAFETY: o points to a live, aligned, exclusively borrowed value.
                            let status = unsafe { c::$rectangle(p[0], p[1], o, detail) };
                            (torsion::torsion_rectangle(p[0], p[1]), status)
                        }
                        "torsion_thin_wall_closed" => {
                            let s = &p[1..];
                            // SAFETY: s is live and aligned, even when empty; o is disjoint.
                            let status =
                                // SAFETY: s and o are live and disjoint; detail is valid or null.
                                unsafe { c::$closed(p[0], s.as_ptr(), s.len() / 2, o, detail) };
                            (torsion::torsion_thin_wall_closed(p[0], &pairs(s)), status)
                        }
                        "torsion_thin_wall_open_approx" => {
                            // SAFETY: p is live and aligned, even when empty; o is disjoint.
                            let status = unsafe { c::$open(p.as_ptr(), p.len() / 2, o, detail) };
                            (torsion::torsion_thin_wall_open_approx(&pairs(p)), status)
                        }
                        _ => panic!("unknown fixture item {item}"),
                    };
                    (want.map(|j| vec![j]), status, vec![out])
                }
            }
        };
    }
    value_replay!(
        f64,
        rm_sections_torsion_circle,
        rm_sections_torsion_hollow_circle,
        rm_sections_torsion_ellipse,
        rm_sections_torsion_equilateral_triangle,
        rm_sections_torsion_rectangle,
        rm_sections_torsion_thin_wall_closed,
        rm_sections_torsion_thin_wall_open_approx,
        rm_sections_polygon_plastic
    );
    value_replay!(
        f32,
        rm_sections_torsion_circle_f32,
        rm_sections_torsion_hollow_circle_f32,
        rm_sections_torsion_ellipse_f32,
        rm_sections_torsion_equilateral_triangle_f32,
        rm_sections_torsion_rectangle_f32,
        rm_sections_torsion_thin_wall_closed_f32,
        rm_sections_torsion_thin_wall_open_approx_f32,
        rm_sections_polygon_plastic_f32
    );

    // Returns (rows, error rows, items) and appends each difference to `failures`.
    fn replay_values<T: ReplayValues>(
        file: &str,
        text: &str,
        failures: &mut Vec<String>,
    ) -> (usize, usize, usize) {
        let start = Instant::now();
        let mut rows = 0;
        let mut errors = 0;
        let mut items = BTreeMap::new();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let mut fields = line.split('\t');
            let item = fields.next().expect("item");
            if item == "item" {
                continue;
            }
            let case = fields.next().expect("case");
            let p: Vec<T> = inputs(fields.next().expect("params"));
            let marker = T::from_f64(-123.25);
            let mut d = detail_marker();
            let (core, status, got) = T::values(item, &p, marker, &raw mut d);
            check_diagnostics(item, &core, d);
            if core.is_err() {
                assert_eq!(T::values(item, &p, marker, core::ptr::null_mut()).1, status);
            }
            rows += 1;
            errors += usize::from(core.is_err());
            *items.entry(item).or_insert(0_usize) += 1;
            let (want_status, want) = match &core {
                Ok(v) => (0, v.clone()),
                Err(e) => (expected_code(item, e), vec![marker; got.len()]),
            };
            let mut found = Vec::new();
            if status != want_status {
                found.push(format!("status {status}, expected {want_status}"));
            }
            let bits = |v: &[T]| -> Vec<u64> { v.iter().copied().map(T::bits).collect() };
            if bits(&got) != bits(&want) {
                found.push(format!("value bits differ: {got:?}, expected {want:?}"));
            }
            failures.extend(
                found
                    .into_iter()
                    .map(|f| format!("{file} {item} {case}: {f}")),
            );
        }
        let elapsed = start.elapsed();
        eprintln!(
            "{file}: {rows} replayed rows, {errors} errors, {} items, {elapsed:?}",
            items.len()
        );
        assert!(
            elapsed < Duration::from_secs(60),
            "{file}: replay exceeds one minute"
        );
        (rows, errors, items.len())
    }

    #[test]
    fn torsion_and_plastic_replay() {
        let mut failures = Vec::new();
        let counts = [
            replay_values::<f64>(
                "torsion.tsv",
                include_str!("../../tests/fixtures/torsion.tsv"),
                &mut failures,
            ),
            replay_values::<f32>(
                "torsion_f32.tsv",
                include_str!("../../tests/fixtures/torsion_f32.tsv"),
                &mut failures,
            ),
            replay_values::<f64>(
                "plastic.tsv",
                include_str!("../../tests/fixtures/plastic.tsv"),
                &mut failures,
            ),
            replay_values::<f32>(
                "plastic_f32.tsv",
                include_str!("../../tests/fixtures/plastic_f32.tsv"),
                &mut failures,
            ),
        ];
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        // (rows, error rows, items) in the order of the files above.
        assert_eq!(counts, [(110, 54, 7), (110, 64, 7), (15, 4, 1), (15, 4, 1)]);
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
            let p: Vec<T> = inputs(fields.next().expect("params"));
            let mut out = marker();
            let mut d = detail_marker();
            let (core, status) = T::call(item, &p, &mut out, &raw mut d);
            check_diagnostics(item, &core, d);
            if core.is_err() {
                assert_eq!(T::call(item, &p, &mut out, core::ptr::null_mut()).1, status);
            }
            errors += usize::from(core.is_err());
            rows += 1;
            *items.entry(item).or_insert(0_usize) += 1;
            for failure in compare(item, core, status, &out) {
                failures.push(format!("{file} {item} {case}: {failure}"));
            }
        }
        let elapsed = start.elapsed();
        eprintln!(
            "{file}: {rows} replayed rows, {errors} errors, {} items, {elapsed:?}",
            items.len()
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert_eq!(rows, 544, "{file}: row count");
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
