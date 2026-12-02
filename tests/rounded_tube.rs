//! Rounded tube oracle replay and geometry properties.
use ricemath_sections::hollow_box_ellipse::HollowRectangle;
use ricemath_sections::{Error, Shape};

#[test]
fn rounded_constructor() {
    // Given valid dimensions, when constructed, then both radii modes are accessible.
    let tube = HollowRectangle::rounded(8.0_f64, 6.0, 0.5, 1.0).unwrap();
    assert_eq!(tube.outer_radius(), 1.0);
    assert_eq!(
        HollowRectangle::new(8.0_f64, 6.0, 0.5)
            .unwrap()
            .outer_radius(),
        0.0
    );
    assert!(tube.section().unwrap().area > 0.0);
}

macro_rules! errors {
    ($name:ident, $ty:ty) => {
        #[test]
        fn $name() {
            // Given invalid dimensions, when constructed, then the first input is named.
            for (b, h, t, r, expected) in [
                (0.0, 6.0, 0.5, 1.0, "width"),
                (8.0, <$ty>::NAN, 0.5, 1.0, "height"),
                (8.0, 6.0, 3.0, 1.0, "thickness"),
                (8.0, 6.0, 0.5, <$ty>::NAN, "outer_radius"),
                (8.0, 6.0, 0.5, <$ty>::INFINITY, "outer_radius"),
                (8.0, 6.0, 0.5, -1.0, "outer_radius"),
                (8.0, 6.0, 0.5, 0.0, "outer_radius"),
                (8.0, 6.0, 0.5, 0.5, "outer_radius"),
                (8.0, 6.0, 0.5, 0.25, "outer_radius"),
                (8.0, 6.0, 0.5, 3.0, "outer_radius"),
                (6.0, 8.0, 0.5, 3.0, "outer_radius"),
                (8.0, 6.0, 0.5, 4.0, "outer_radius"),
            ] {
                assert!(matches!(HollowRectangle::<$ty>::rounded(b, h, t, r),
                    Err(Error::InvalidInput { name, .. }) if name == expected));
            }
        }
    };
}
errors!(errors_f64, f64);
errors!(errors_f32, f32);

macro_rules! replay {
    ($name:ident, $ty:ty, $kind:literal) => {
        #[test]
        fn $name() {
            let data = include_str!("data/rounded_tube.tsv");
            assert!(data.contains("bound: each field k*eps*abs(reference)"));
            let mut count = 0;
            for line in data
                .lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
            {
                let f: Vec<_> = line.split_whitespace().collect();
                assert_eq!(f.len(), 12);
                if f[0] != $kind {
                    continue;
                }
                let v: Vec<$ty> = f[2..].iter().map(|s| s.parse().unwrap()).collect();
                let [b, h, t, ro, area, ix, iy, zx, zy, k] = v[..] else {
                    panic!("columns")
                };
                assert!(k >= 32.0 && k.log2().fract().abs() < <$ty>::EPSILON);
                let close = |a: $ty, reference: $ty| {
                    assert!(a.is_finite());
                    assert!(
                        (a - reference).abs() <= k * <$ty>::EPSILON * reference.abs(),
                        "{} {}: {a} versus {reference}",
                        $kind,
                        f[1]
                    );
                };
                let fields = |b, h, t, r| {
                    let s = HollowRectangle::rounded(b, h, t, r)
                        .unwrap()
                        .section()
                        .unwrap();
                    assert_eq!((s.cx, s.cy, s.ixy), (b / 2.0, h / 2.0, 0.0));
                    [s.area, s.ixx, s.iyy, s.zpx.unwrap(), s.zpy.unwrap()]
                };
                // Given each typed row, when evaluated, then all oracle bounds hold.
                let actual = fields(b, h, t, ro);
                for (a, r) in actual.into_iter().zip([area, ix, iy, zx, zy]) {
                    close(a, r);
                }
                // Given doubled lengths, when evaluated, then dimensional powers hold.
                for ((a, r), factor) in fields(b * 2.0, h * 2.0, t * 2.0, ro * 2.0)
                    .into_iter()
                    .zip(actual)
                    .zip([4.0, 16.0, 16.0, 8.0, 8.0])
                {
                    close(a, r * factor);
                }
                // Given exchanged axes, when evaluated, then moments exchange.
                for (a, r) in fields(h, b, t, ro).into_iter().zip([area, iy, ix, zy, zx]) {
                    close(a, r);
                }
                // Given the sharp tube, rounding removes corner area and reduces moments.
                let sharp = HollowRectangle::new(b, h, t).unwrap().section().unwrap();
                let ri = ro - t;
                close(
                    actual[0],
                    sharp.area - (4.0 - <$ty as ricemath_sections::Float>::PI) * t * (ro + ri),
                );
                for (a, upper) in actual.into_iter().zip([
                    sharp.area,
                    sharp.ixx,
                    sharp.iyy,
                    sharp.zpx.unwrap(),
                    sharp.zpy.unwrap(),
                ]) {
                    assert!(a < upper);
                }
                count += 1;
            }
            assert_eq!(count, 20);
        }
    };
}
replay!(rounded_f64, f64, "f64");
replay!(rounded_f32, f32, "f32");
