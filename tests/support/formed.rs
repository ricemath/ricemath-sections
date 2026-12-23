//! Replay independent generated references and dimensional properties.
use super::common;
use ricemath_sections::{Error, Float, Section};

pub(crate) fn replay<T: Float>(
    text: &str,
    kind: &str,
    radius: bool,
    compute: impl Fn(&str, &[T]) -> Result<Section<T>, Error>,
) {
    let mut count = 0;
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields[0] != kind {
            continue;
        }
        let values: Vec<T> = fields[3..]
            .iter()
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let p = &values[..5];
        let s = compute(fields[1], p).unwrap();
        let close = |actual: T, expected: T, scale: T| {
            assert!(actual.is_finite() && expected.is_finite());
            assert!(
                (actual - expected).abs() <= T::from_f64(128.0) * T::EPSILON * scale.abs(),
                "{} {} {}: {} vs {}",
                fields[0],
                fields[1],
                fields[2],
                actual.to_f64(),
                expected.to_f64()
            );
        };
        // Route O, checked against route S by the generator, through common field ordering.
        let actual = common::fields(&s);
        for (index, expected) in values[5..].iter().copied().enumerate() {
            let scale = if index == 5 { s.polar } else { expected };
            close(T::from_f64(actual[index].unwrap()), expected, scale);
        }
        // Route P: dimensional scaling, principal invariants and all derived elastic fields.
        let scaled: Vec<_> = p
            .iter()
            .enumerate()
            .map(|(i, v)| if i < 4 || radius { *v * T::TWO } else { *v })
            .collect();
        let doubled = common::fields(&compute(fields[1], &scaled).unwrap());
        for (index, power) in [
            2, 1, 1, 4, 4, 4, 4, 4, 4, 0, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3,
        ]
        .into_iter()
        .enumerate()
        {
            match (actual[index], doubled[index]) {
                (Some(a), Some(b)) => {
                    let factor = T::from_f64(2.0_f64.powi(power));
                    let scale = if index == 5 {
                        s.polar * factor
                    } else {
                        T::ONE + T::from_f64(b).abs()
                    };
                    close(T::from_f64(b), T::from_f64(a) * factor, scale);
                }
                (None, None) => (),
                _ => panic!("optional field changed on scaling"),
            }
        }
        close(s.polar, s.ixx + s.iyy, s.polar);
        close(s.i1 + s.i2, s.polar, s.polar);
        close(s.rx * s.rx * s.area, s.ixx, s.ixx);
        close(s.ry * s.ry * s.area, s.iyy, s.iyy);
        close(s.zx_top * s.c_top, s.ixx, s.ixx);
        close(s.zx_bottom * s.c_bottom, s.ixx, s.ixx);
        close(s.zy_left * s.c_left, s.iyy, s.iyy);
        close(s.zy_right * s.c_right, s.iyy, s.iyy);
        assert!(s.i1 >= s.i2 && s.i2 >= T::ZERO);
        if p[4] > T::ZERO {
            assert!(s.zpx.is_none() && s.zpy.is_none());
        }
        count += 1;
    }
    assert_eq!(count, if radius { 21 } else { 14 });
}
