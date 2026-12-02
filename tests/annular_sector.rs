//! Annular sector oracle replay and independent geometry properties.
use ricemath_sections::circular::CircularSector;
use ricemath_sections::{Error, Shape};

macro_rules! checks {
    ($name:ident, $ty:ty, $kind:literal) => {
        #[test]
        fn $name() {
            // Given typed oracle rows, when evaluated, then all reference bounds hold.
            let data = std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"), "/tests/data/annular_sector.tsv"
            )).expect("generated oracle data");
            let mut count = 0;
            for line in data.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
                let f: Vec<_> = line.split_whitespace().collect();
                if f[0] != $kind { continue; }
                let v: Vec<$ty> = f[2..].iter().map(|v| v.parse().unwrap()).collect();
                let [r, inner, a, area, cx, cy, ixx, iyy, zpy, height, k] = v[..] else {
                    panic!("oracle columns");
                };
                assert!(k >= 32.0 && k.log2().fract().abs() < <$ty>::EPSILON);
                let close = |x: $ty, y: $ty, scale: $ty, factor: $ty| {
                    assert!(x.is_finite() && y.is_finite());
                    assert!((x-y).abs() <= factor * <$ty>::EPSILON * scale,
                        "{} {}: {x} vs {y}", $kind, f[1]);
                };
                let shape = CircularSector::annular(r, inner, a).unwrap();
                assert_eq!(shape.radius(), r);
                assert_eq!(shape.inner_radius(), inner);
                assert_eq!(shape.half_angle(), a);
                let s = shape.section().unwrap();
                for (actual, expected, scale) in [
                    (s.area, area, area), (s.cx, cx, r), (s.cy, cy, r),
                    (s.ixx, ixx, ixx), (s.iyy, iyy, iyy),
                    (s.zpy.unwrap(), zpy, zpy), (s.c_bottom+s.c_top, height, r),
                    (s.c_left+s.c_right, 2.0*cx, r),
                ] { close(actual, expected, scale, k); }
                assert_eq!(s.ixy, 0.0);
                assert!(s.zpx.is_none());
                // Given concentric sectors, then area, iyy and zpy subtract.
                let outer = CircularSector::new(r, a).unwrap().section().unwrap();
                let hole = CircularSector::new(inner, a).unwrap().section().unwrap();
                for (actual, expected, scale) in [
                    (s.area, outer.area-hole.area, outer.area),
                    (s.iyy, outer.iyy-hole.iyy, outer.iyy),
                    (s.zpy.unwrap(), outer.zpy.unwrap()-hole.zpy.unwrap(), outer.zpy.unwrap()),
                ] { close(actual, expected, scale, 64.0); }
                // Given doubled lengths, then area, moments and moduli scale.
                let d = CircularSector::annular(2.0*r, 2.0*inner, a).unwrap().section().unwrap();
                for (actual, expected) in [(d.area, 4.0*s.area), (d.ixx, 16.0*s.ixx),
                    (d.iyy, 16.0*s.iyy), (d.zpy.unwrap(), 8.0*s.zpy.unwrap())] {
                    close(actual, expected, expected.abs(), 64.0);
                }
                count += 1;
            }
            assert_eq!(count, 10);
            // Given a vanishing inner radius, then the solid-sector limit holds.
            for a in [0.01, 1.0, 2.0, 3.0] {
                let radius: $ty = 2.0;
                let solid = CircularSector::new(radius, a).unwrap();
                assert_eq!(solid.inner_radius(), 0.0);
                let s = solid.section().unwrap();
                let t = CircularSector::annular(2.0, <$ty>::EPSILON, a).unwrap().section().unwrap();
                for (x,y) in [(s.area,t.area),(s.ixx,t.ixx),(s.iyy,t.iyy),
                    (s.cy,t.cy),(s.zpy.unwrap(),t.zpy.unwrap())] {
                    assert!((x-y).abs() <= 64.0*<$ty>::EPSILON*y.abs());
                }
            }
            // Given invalid dimensions, then checks retain parameter names and order.
            for (r, inner, a, name) in [
                (0.0, 0.0, 0.0, "radius"), (1.0, 0.0, 0.0, "half_angle"),
                (1.0, 0.0, 1.0, "inner_radius"), (1.0, -1.0, 1.0, "inner_radius"),
                (1.0, 1.0, 1.0, "inner_radius"), (1.0, 2.0, 1.0, "inner_radius"),
                (1.0, <$ty>::NAN, 1.0, "inner_radius"),
                (1.0, <$ty>::INFINITY, 1.0, "inner_radius"),
                (<$ty>::NAN, 0.5, 1.0, "radius"),
                (1.0, 0.5, <$ty>::INFINITY, "half_angle"),
                (1.0, 0.5, 4.0, "half_angle"),
            ] {
                assert!(matches!(CircularSector::annular(r, inner, a),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name));
            }
        }
    };
}
checks!(annular_f64, f64, "f64");
checks!(annular_f32, f32, "f32");
