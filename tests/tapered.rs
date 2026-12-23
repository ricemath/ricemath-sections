//! Given tapered flanges, when the slope is zero, then sharp results are unchanged.
use ricemath_sections::Shape;
use ricemath_sections::channel_tee::Channel;
use ricemath_sections::i_shape::IShape;

#[test]
fn zero_slope_keeps_sharp_results() {
    assert_eq!(
        Channel::tapered(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        Channel::new(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
    assert_eq!(
        IShape::symmetric_tapered(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        IShape::symmetric(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
}

pub mod common;
#[path = "support/formed.rs"]
mod formed;
use ricemath_sections::{Error, Float, Section};

fn compute<T: Float>(kind: &str, p: &[T]) -> Result<Section<T>, Error> {
    match kind {
        "i" => IShape::symmetric_tapered(p[0], p[1], p[2], p[3], p[4])?.section(),
        "channel" => Channel::tapered(p[0], p[1], p[2], p[3], p[4])?.section(),
        _ => panic!("unknown generated shape"),
    }
}
#[test]
fn references_f64() {
    formed::replay::<f64>(include_str!("data/tapered.tsv"), "f64", false, compute);
}
#[test]
fn references_f32() {
    formed::replay::<f32>(include_str!("data/tapered.tsv"), "f32", false, compute);
}
#[test]
fn invalid_arguments_and_root_collision() {
    for kind in ["i", "channel"] {
        for (index, expected) in [
            (0, "depth"),
            (1, "flange_width"),
            (2, "flange_thickness"),
            (3, "web_thickness"),
        ] {
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
                let mut p = [10.0, 6.0, 1.0, 0.5, 0.1];
                p[index] = bad;
                assert!(
                    matches!(compute(kind,&p), Err(Error::InvalidInput { name, .. }) if name == expected)
                );
            }
        }
        for slope in [-0.1, f64::NAN, f64::INFINITY, 10.0] {
            assert!(matches!(
                compute(kind, &[10.0, 6.0, 1.0, 0.5, slope]),
                Err(Error::InvalidInput { name: "slope", .. })
            ));
        }
        // Given exactly colliding roots, then the slope is rejected.
        let b = if kind == "i" { 3.0 } else { 2.0 };
        assert!(matches!(
            compute(kind, &[4.0, b, 1.0, 1.0, 1.0]),
            Err(Error::InvalidInput { name: "slope", .. })
        ));
        assert!(compute(kind, &[10.0, 6.0, 5.0, 0.5, 0.1]).is_err());
        assert!(compute(kind, &[10.0, 6.0, 1.0, 6.0, 0.1]).is_err());
        for scale in [1e-100, 1e100] {
            assert!(matches!(
                compute(kind, &[10.0 * scale, 6.0 * scale, scale, 0.5 * scale, 0.1]),
                Err(Error::OutOfRange { .. })
            ));
        }
    }
}
