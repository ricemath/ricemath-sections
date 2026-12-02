//! Given typed fillet oracles, when evaluated, then bounds and route P hold.
use ricemath_sections::i_shape::IShape;
use ricemath_sections::{Error, Shape};

macro_rules! replay {
    ($name:ident, $ty:ty, $kind:literal) => {
        #[test]
        fn $name() {
            let mut count = 0;
            for line in include_str!("data/i_fillet.tsv").lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
            {
                let fields: Vec<_> = line.split_whitespace().collect();
                assert_eq!(fields.len(), 13);
                if fields[0] != $kind { continue; }
                let values: Vec<$ty> = fields[2..].iter()
                    .map(|v| v.parse().expect("numeric oracle field")).collect();
                let [d, b, t, w, r, area, ixx, iyy, zpx, zpy, k] = values[..] else {
                    panic!("oracle columns");
                };
                assert!(k >= 32.0 && k.log2().fract().abs() < <$ty>::EPSILON);
                let close = |a: $ty, b: $ty| {
                    assert!(a.is_finite() && b.is_finite());
                    assert!((a - b).abs() <= k * <$ty>::EPSILON * b.abs(),
                        "{} {}: {a} versus {b}", $kind, fields[1]);
                };
                let shape = IShape::symmetric_filleted(d, b, t, w, r).unwrap();
                close(shape.root_radius(), r);
                let s = shape.section().unwrap();
                let actual = [s.area, s.ixx, s.iyy, s.zpx.unwrap(), s.zpy.unwrap()];
                for (a, expected) in actual.into_iter().zip([area, ixx, iyy, zpx, zpy]) {
                    close(a, expected);
                }
                close(s.cx, b / 2.0);
                close(s.cy, d / 2.0);
                assert!(s.ixy.abs() < <$ty>::MIN_POSITIVE);
                let sharp = IShape::symmetric(d, b, t, w).unwrap();
                assert!(sharp.root_radius().abs() < <$ty>::MIN_POSITIVE);
                let base = sharp.section().unwrap();
                close(s.area, base.area + (4.0 - <$ty as ricemath_sections::Float>::PI) * r * r);
                for (a, old) in actual.into_iter().zip([
                    base.area, base.ixx, base.iyy, base.zpx.unwrap(), base.zpy.unwrap()
                ]) {
                    // Tiny roots can add less than one rounding unit in f32.
                    assert!(a >= old || (a - old).abs() <= k * <$ty>::EPSILON * old);
                    if r > 0.001 { assert!(a > old); }
                }
                // Given doubled lengths, all dimensional powers must agree.
                let doubled = IShape::symmetric_filleted(
                    d * 2.0, b * 2.0, t * 2.0, w * 2.0, r * 2.0
                ).unwrap().section().unwrap();
                for (a, expected) in [doubled.area, doubled.ixx, doubled.iyy,
                    doubled.zpx.unwrap(), doubled.zpy.unwrap()].into_iter().zip([
                    s.area * 4.0, s.ixx * 16.0, s.iyy * 16.0,
                    s.zpx.unwrap() * 8.0, s.zpy.unwrap() * 8.0
                ]) { close(a, expected); }
                close(shape.shear_centre_y(), sharp.shear_centre_y());
                close(shape.warping_constant(), sharp.warping_constant());
                count += 1;
            }
            assert_eq!(count, 10);
            // Given invalid radii, then the first error names root_radius.
            for r in [0.0, -1.0, <$ty>::NAN, <$ty>::INFINITY, <$ty>::NEG_INFINITY,
                4.0, 2.75, 5.0] {
                assert!(matches!(IShape::<$ty>::symmetric_filleted(10.0, 6.0, 1.0, 0.5, r),
                    Err(Error::InvalidInput { name: "root_radius", .. })));
            }
            // Given a depth-limited root, equality is also invalid.
            assert!(matches!(IShape::<$ty>::symmetric_filleted(3.0, 20.0, 1.0, 0.5, 0.5),
                Err(Error::InvalidInput { name: "root_radius", .. })));
            // Given invalid base dimensions and radius, base checks run first.
            for (p, name) in [
                ([0.0, 6.0, 1.0, 0.5], "depth"),
                ([10.0, 0.0, 1.0, 0.5], "flange_width"),
                ([10.0, 6.0, 5.0, 0.5], "flange_thickness"),
                ([10.0, 6.0, 1.0, 6.0], "web_thickness"),
            ] {
                let [d, b, t, w]: [$ty; 4] = p;
                assert!(matches!(IShape::symmetric_filleted(d, b, t, w, <$ty>::NAN),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name));
            }
        }
    };
}

replay!(fillets_f64, f64, "f64");
replay!(fillets_f32, f32, "f32");
