//! Given root fillets, when the radius is zero, then sharp results are unchanged.
use ricemath_sections::Shape;
use ricemath_sections::angle_z::Angle;
use ricemath_sections::channel_tee::{Channel, Tee};

#[test]
fn zero_radius_keeps_sharp_results() {
    assert_eq!(
        Channel::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        Channel::new(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
    assert_eq!(
        Tee::filleted(10.0_f64, 6.0, 1.0, 0.5, 0.0)
            .unwrap()
            .section(),
        Tee::new(10.0, 6.0, 1.0, 0.5).unwrap().section()
    );
    assert_eq!(
        Angle::filleted(6.0_f64, 10.0, 0.5, 0.0).unwrap().section(),
        Angle::new(6.0, 10.0, 0.5).unwrap().section()
    );
}

pub mod common;
#[path = "support/formed.rs"]
mod formed;
use ricemath_sections::{Error, Float, Section};

fn compute<T: Float>(kind: &str, p: &[T]) -> Result<Section<T>, Error> {
    match kind {
        "channel" => Channel::filleted(p[0], p[1], p[2], p[3], p[4])?.section(),
        "tee" => Tee::filleted(p[0], p[1], p[2], p[3], p[4])?.section(),
        "angle" => Angle::filleted(p[1], p[0], p[2], p[4])?.section(),
        _ => panic!("unknown generated shape"),
    }
}

#[test]
fn references_f64() {
    formed::replay::<f64>(include_str!("data/fillets.tsv"), "f64", true, compute);
}
#[test]
fn references_f32() {
    formed::replay::<f32>(include_str!("data/fillets.tsv"), "f32", true, compute);
}

#[test]
fn invalid_arguments_and_strict_tangency() {
    // Given each bounded argument is invalid, construction identifies that argument.
    for kind in ["channel", "tee", "angle"] {
        for (index, name) in [
            (0, "depth"),
            (1, "flange_width"),
            (2, "flange_thickness"),
            (3, "web_thickness"),
        ] {
            if kind == "angle" && index == 3 {
                continue;
            }
            let expected = if kind == "angle" {
                ["leg_y", "leg_x", "thickness"][index]
            } else {
                name
            };
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
                let mut p = [10.0, 6.0, 1.0, 0.5, 0.4];
                p[index] = bad;
                assert!(
                    matches!(compute(kind,&p), Err(Error::InvalidInput { name, .. }) if name == expected)
                );
            }
        }
        for radius in [-1.0, f64::NAN, f64::INFINITY, 10.0] {
            assert!(matches!(
                compute(kind, &[10.0, 6.0, 1.0, 0.5, radius]),
                Err(Error::InvalidInput {
                    name: "root_radius",
                    ..
                })
            ));
        }
    }
}

#[test]
fn strict_tangency_and_range_errors() {
    for (kind, p) in [
        ("channel", [4.0, 6.0, 1.0, 0.5, 1.0]),  // clear height / 2
        ("channel", [20.0, 2.0, 1.0, 0.5, 1.5]), // overhang
        ("tee", [10.0, 6.0, 1.0, 0.5, 2.75]),    // overhang
        ("tee", [2.0, 10.0, 1.0, 0.5, 1.0]),     // clear height
        ("angle", [10.0, 6.0, 1.0, 0.5, 5.0]),   // horizontal clear leg
        ("angle", [3.0, 6.0, 1.0, 0.5, 2.0]),    // vertical clear leg
    ] {
        assert!(matches!(
            compute(kind, &p),
            Err(Error::InvalidInput {
                name: "root_radius",
                ..
            })
        ));
    }
    for kind in ["channel", "tee", "angle"] {
        let mut p = [10.0, 6.0, 1.0, 0.5, 0.4];
        p[2] = 10.0;
        assert!(compute(kind, &p).is_err());
        if kind != "angle" {
            p[2] = 1.0;
            p[3] = 6.0;
            assert!(compute(kind, &p).is_err());
        }
        for scale in [1e-100, 1e100] {
            let p = [10.0 * scale, 6.0 * scale, scale, 0.5 * scale, 0.4 * scale];
            assert!(matches!(compute(kind, &p), Err(Error::OutOfRange { .. })));
        }
    }
}
