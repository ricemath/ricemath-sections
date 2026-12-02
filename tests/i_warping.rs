//! Thin-wall oracle replay and geometry properties, independent of section results.
use ricemath_sections::i_shape::IShape;

macro_rules! replay {
    ($name:ident, $ty:ty, $kind:literal) => {
        #[test]
        fn $name() {
            let data = include_str!("data/i_warping.tsv");
            assert!(data.contains("bound: Cw k*eps*abs(reference); y_sc k*eps*depth"));
            let mut count = 0;
            for line in data
                .lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
            {
                let fields: Vec<_> = line.split_whitespace().collect();
                assert_eq!(fields.len(), 11);
                if fields[0] != $kind {
                    continue;
                }
                let values: Vec<$ty> = fields[2..]
                    .iter()
                    .map(|v| v.parse().expect("numeric fixture field"))
                    .collect();
                let [d, bt, tt, bb, tb, tw, y, cw, k] = values[..] else {
                    panic!("fixture columns");
                };
                assert!(k >= 32.0 && k.log2().fract().abs() < <$ty>::EPSILON);
                let close = |a: $ty, b: $ty, scale: $ty| {
                    assert!(a.is_finite() && b.is_finite());
                    assert!(
                        (a - b).abs() <= k * <$ty>::EPSILON * scale,
                        "{} {}: {a} versus {b}",
                        $kind,
                        fields[1]
                    );
                };
                // Given a typed oracle row, when evaluated, then both bounds hold.
                let shape = IShape::new(d, bt, tt, bb, tb, tw).expect("valid row");
                let actual_y = shape.shear_centre_y();
                let actual_cw = shape.warping_constant();
                close(actual_y, y, d);
                close(actual_cw, cw, cw.abs());
                assert!(actual_cw > 0.0);
                // Given doubled lengths, then y doubles and Cw scales by 2^6.
                let doubled =
                    IShape::new(d * 2.0, bt * 2.0, tt * 2.0, bb * 2.0, tb * 2.0, tw * 2.0)
                        .expect("scaled row");
                close(doubled.shear_centre_y(), actual_y * 2.0, d * 2.0);
                close(doubled.warping_constant(), actual_cw * 64.0, cw * 64.0);
                // Given exchanged flanges, then y reflects and Cw is unchanged.
                let swapped = IShape::new(d, bb, tb, bt, tt, tw).expect("swapped row");
                close(swapped.shear_centre_y(), d - actual_y, d);
                close(swapped.warping_constant(), actual_cw, cw);
                // Given equal flanges, then the shear centre is at half depth.
                if (bt - bb).abs() < <$ty>::MIN_POSITIVE && (tt - tb).abs() < <$ty>::MIN_POSITIVE {
                    let symmetric = IShape::symmetric(d, bt, tt, tw).expect("symmetric row");
                    close(symmetric.shear_centre_y(), d / 2.0, d);
                    close(symmetric.warping_constant(), actual_cw, cw);
                }
                count += 1;
            }
            assert_eq!(count, 15);
        }
    };
}

replay!(thin_wall_f64, f64, "f64");
replay!(thin_wall_f32, f32, "f32");
