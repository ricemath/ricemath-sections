//! Special floating-point inputs must return documented results without unwinding.
use ricemath_sections::{Error, Section, Shape};
use std::panic::{UnwindSafe, catch_unwind};

fn call<R>(context: &str, f: impl FnOnce() -> R + UnwindSafe) -> R {
    catch_unwind(f).unwrap_or_else(|_| panic!("panicked: {context}"))
}

fn invalid<R: std::fmt::Debug>(result: Result<R, Error>, name: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name),
        "expected InvalidInput({name}), got {result:?}"
    );
}

macro_rules! edge_inputs {
    ($module:ident, $float:ident) => {
        mod $module {
            use super::*;
            use ricemath_sections::{
                angle_z::*, basic::*, channel_tee::*, circular::*, composite::Composite,
                hollow_box_ellipse::*, i_shape::IShape, plastic::polygon_plastic, polygon::polygon,
                segment::CircularSegment, straight::*, torsion::*, transform::*,
            };
            type T = $float;
            const E: [T; 8] = [
                T::NAN,
                T::INFINITY,
                T::NEG_INFINITY,
                -0.0,
                0.0,
                T::from_bits(1),
                T::MAX,
                -T::MAX,
            ];

            fn finite(s: Section<T>) {
                let fields = [
                    s.area,
                    s.cx,
                    s.cy,
                    s.ixx,
                    s.iyy,
                    s.ixy,
                    s.polar,
                    s.i1,
                    s.i2,
                    s.theta,
                    s.rx,
                    s.ry,
                    s.r1,
                    s.r2,
                    s.c_left,
                    s.c_right,
                    s.c_bottom,
                    s.c_top,
                    s.zx_bottom,
                    s.zx_top,
                    s.zy_left,
                    s.zy_right,
                ];
                assert!(
                    fields
                        .into_iter()
                        .chain(s.zpx)
                        .chain(s.zpy)
                        .all(T::is_finite),
                    "nonfinite section: {s:?}"
                );
            }

            fn section(result: Result<Section<T>, Error>) {
                match result {
                    Ok(s) => finite(s),
                    Err(Error::OutOfRange { .. }) => {}
                    other => panic!("unexpected section result: {other:?}"),
                }
            }

            // Relations from the public input contracts, checked after individual arguments.
            fn relation(item: &str, a: &[T]) -> Option<&'static str> {
                match item {
                    "HollowCircle::new" | "torsion_hollow_circle" if 2.0 * a[1] >= a[0] => {
                        Some("thickness")
                    }
                    "HollowRectangle::new" if 2.0 * a[2] >= a[0] || 2.0 * a[2] >= a[1] => {
                        Some("thickness")
                    }
                    "HollowEllipse::new" if a[2] >= a[0] => Some("inner_width"),
                    "HollowEllipse::new" if a[3] >= a[1] => Some("inner_height"),
                    "CircularSector::new" | "CircularSegment::new"
                        if a[1] > std::$float::consts::PI =>
                    {
                        Some("half_angle")
                    }
                    "IShape::new" if a[2] + a[4] >= a[0] => Some("top_thickness"),
                    "IShape::new" if a[5] >= a[1] || a[5] >= a[3] => Some("web_thickness"),
                    "IShape::symmetric" | "Channel::new" | "ZShape::new" if 2.0 * a[2] >= a[0] => {
                        Some("flange_thickness")
                    }
                    "Tee::new" if a[2] >= a[0] => Some("flange_thickness"),
                    "IShape::symmetric" | "Channel::new" | "Tee::new" | "ZShape::new"
                        if a[3] >= a[1] =>
                    {
                        Some("web_thickness")
                    }
                    "Angle::new" if a[2] >= a[0] || a[2] >= a[1] => Some("thickness"),
                    "Angle::equal" if a[1] >= a[0] => Some("thickness"),
                    _ => None,
                }
            }

            fn args<R: std::fmt::Debug, const N: usize>(
                item: &str,
                names: [&str; N],
                base: [T; N],
                offset: Option<usize>,
                f: impl Fn([T; N]) -> Result<R, Error> + std::panic::RefUnwindSafe,
                ok: impl Fn(R),
            ) {
                ok(call(item, || f(base)).expect("valid base input"));
                for i in 0..N {
                    for value in E {
                        let mut input = base;
                        input[i] = value;
                        let context = format!("{item}({input:?}), {}", names[i]);
                        let result = call(&context, || f(input));
                        if !value.is_finite() || (offset != Some(i) && value <= 0.0) {
                            invalid(result, names[i]);
                        } else if let Some(name) = relation(item, &input) {
                            invalid(result, name);
                        } else {
                            match result {
                                Ok(r) => ok(r),
                                Err(Error::OutOfRange { .. }) => {}
                                other => panic!("{context}: {other:?}"),
                            }
                        }
                    }
                }
            }

            fn shape<S: Shape<T> + std::fmt::Debug + std::panic::RefUnwindSafe, const N: usize>(
                item: &str,
                names: [&str; N],
                base: [T; N],
                offset: Option<usize>,
                f: impl Fn([T; N]) -> Result<S, Error> + std::panic::RefUnwindSafe,
            ) {
                args(item, names, base, offset, f, |s| {
                    section(call(&format!("{item}.section on {s:?}"), || s.section()));
                });
            }

            #[test]
            fn constructors() {
                shape(
                    "Rectangle::new",
                    ["width", "height"],
                    [2.0, 1.0],
                    None,
                    |a| Rectangle::new(a[0], a[1]),
                );
                shape("Circle::new", ["diameter"], [2.0], None, |a| {
                    Circle::new(a[0])
                });
                shape(
                    "HollowCircle::new",
                    ["diameter", "thickness"],
                    [4.0, 0.5],
                    None,
                    |a| HollowCircle::new(a[0], a[1]),
                );
                shape(
                    "HollowRectangle::new",
                    ["width", "height", "thickness"],
                    [4.0, 6.0, 0.5],
                    None,
                    |a| HollowRectangle::new(a[0], a[1], a[2]),
                );
                shape("Ellipse::new", ["width", "height"], [4.0, 2.0], None, |a| {
                    Ellipse::new(a[0], a[1])
                });
                shape(
                    "HollowEllipse::new",
                    ["width", "height", "inner_width", "inner_height"],
                    [4.0, 6.0, 2.0, 3.0],
                    None,
                    |a| HollowEllipse::new(a[0], a[1], a[2], a[3]),
                );
                shape(
                    "Triangle::new",
                    ["base", "height", "apex_offset"],
                    [4.0, 3.0, 2.0],
                    Some(2),
                    |a| Triangle::new(a[0], a[1], a[2]),
                );
                shape(
                    "Trapezoid::new",
                    ["bottom_width", "top_width", "height"],
                    [4.0, 2.0, 3.0],
                    None,
                    |a| Trapezoid::new(a[0], a[1], a[2]),
                );
                shape("RegularPolygon::new", ["circumradius"], [2.0], None, |a| {
                    RegularPolygon::new(4, a[0])
                });
                shape(
                    "CircularSector::new",
                    ["radius", "half_angle"],
                    [2.0, 1.0],
                    None,
                    |a| CircularSector::new(a[0], a[1]),
                );
                shape(
                    "CircularSegment::new",
                    ["radius", "half_angle"],
                    [2.0, 1.0],
                    None,
                    |a| CircularSegment::new(a[0], a[1]),
                );
                shape("Semicircle::new", ["diameter"], [2.0], None, |a| {
                    Semicircle::new(a[0])
                });
                shape(
                    "IShape::new",
                    [
                        "depth",
                        "top_width",
                        "top_thickness",
                        "bottom_width",
                        "bottom_thickness",
                        "web_thickness",
                    ],
                    [10.0, 6.0, 1.0, 4.0, 0.5, 0.5],
                    None,
                    |a| IShape::new(a[0], a[1], a[2], a[3], a[4], a[5]),
                );
                shape(
                    "IShape::symmetric",
                    ["depth", "flange_width", "flange_thickness", "web_thickness"],
                    [10.0, 6.0, 1.0, 0.5],
                    None,
                    |a| IShape::symmetric(a[0], a[1], a[2], a[3]),
                );
                shape(
                    "Channel::new",
                    ["depth", "flange_width", "flange_thickness", "web_thickness"],
                    [10.0, 4.0, 1.0, 0.5],
                    None,
                    |a| Channel::new(a[0], a[1], a[2], a[3]),
                );
                shape(
                    "Tee::new",
                    ["depth", "flange_width", "flange_thickness", "web_thickness"],
                    [10.0, 4.0, 1.0, 0.5],
                    None,
                    |a| Tee::new(a[0], a[1], a[2], a[3]),
                );
                shape(
                    "Angle::new",
                    ["leg_x", "leg_y", "thickness"],
                    [4.0, 3.0, 0.5],
                    None,
                    |a| Angle::new(a[0], a[1], a[2]),
                );
                shape(
                    "Angle::equal",
                    ["leg", "thickness"],
                    [4.0, 0.5],
                    None,
                    |a| Angle::equal(a[0], a[1]),
                );
                shape(
                    "ZShape::new",
                    ["depth", "flange_width", "flange_thickness", "web_thickness"],
                    [10.0, 4.0, 1.0, 0.5],
                    None,
                    |a| ZShape::new(a[0], a[1], a[2], a[3]),
                );
            }

            #[test]
            fn torsion_arguments() {
                let ok = |j: T| assert!(j.is_finite() && j >= T::MIN_POSITIVE);
                args(
                    "torsion_circle",
                    ["diameter"],
                    [2.0],
                    None,
                    |a| torsion_circle(a[0]),
                    ok,
                );
                args(
                    "torsion_ellipse",
                    ["width", "height"],
                    [4.0, 2.0],
                    None,
                    |a| torsion_ellipse(a[0], a[1]),
                    ok,
                );
                args(
                    "torsion_equilateral_triangle",
                    ["side"],
                    [2.0],
                    None,
                    |a| torsion_equilateral_triangle(a[0]),
                    ok,
                );
                args(
                    "torsion_hollow_circle",
                    ["diameter", "thickness"],
                    [4.0, 0.5],
                    None,
                    |a| torsion_hollow_circle(a[0], a[1]),
                    ok,
                );
                args(
                    "torsion_rectangle",
                    ["width", "height"],
                    [4.0, 2.0],
                    None,
                    |a| torsion_rectangle(a[0], a[1]),
                    ok,
                );
            }

            #[test]
            fn side_counts() {
                for sides in [0, 1, 2] {
                    invalid(
                        call(&format!("RegularPolygon::new({sides})"), || {
                            RegularPolygon::new(sides, 1.0 as T)
                        }),
                        "sides",
                    );
                }
                let p = call("RegularPolygon::new(u32::MAX)", || {
                    RegularPolygon::new(u32::MAX, 1.0 as T)
                })
                .unwrap();
                assert_eq!(p.sides(), u32::MAX);
            }

            #[test]
            fn slices() {
                let line: [[T; 2]; 3] = [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]];
                for count in 0..3 {
                    let v = &line[..count];
                    assert_eq!(
                        call("polygon short slice", || polygon(v)),
                        Err(Error::TooFewVertices { count })
                    );
                    assert_eq!(
                        call("polygon_plastic short slice", || polygon_plastic(v)),
                        Err(Error::TooFewVertices { count })
                    );
                }
                assert_eq!(
                    call("polygon collinear", || polygon(&line)),
                    Err(Error::ZeroArea)
                );
                assert_eq!(
                    call("polygon_plastic collinear", || polygon_plastic(&line)),
                    Err(Error::ZeroArea)
                );
                let base: [[T; 2]; 3] = [[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]];
                for vertex in 0..3 {
                    for axis in 0..2 {
                        for value in &E[..3] {
                            let mut v = base;
                            v[vertex][axis] = *value;
                            let context = format!("vertices {v:?}");
                            invalid(call(&context, || polygon(&v)), "vertices");
                            invalid(call(&context, || polygon_plastic(&v)), "vertices");
                        }
                    }
                }
                invalid(
                    call("closed empty", || torsion_thin_wall_closed(1.0 as T, &[])),
                    "segments",
                );
                invalid(
                    call("open empty", || torsion_thin_wall_open_approx::<T>(&[])),
                    "segments",
                );
                for axis in 0..2 {
                    for value in E {
                        let mut segments = [[2.0 as T, 0.1]];
                        segments[0][axis] = value;
                        let context = format!("segments {segments:?}");
                        let closed = call(&context, || torsion_thin_wall_closed(1.0, &segments));
                        let open = call(&context, || torsion_thin_wall_open_approx(&segments));
                        for result in [closed, open] {
                            if !value.is_finite() || value <= 0.0 {
                                invalid(result, "segments");
                            } else {
                                match result {
                                    Ok(j) => assert!(j.is_finite() && j >= T::MIN_POSITIVE),
                                    Err(Error::OutOfRange { .. }) => {}
                                    other => panic!("{context}: {other:?}"),
                                }
                            }
                        }
                    }
                }
                args(
                    "torsion_thin_wall_closed",
                    ["enclosed_area"],
                    [1.0],
                    None,
                    |a| torsion_thin_wall_closed(a[0], &[[2.0, 0.1]]),
                    |j| assert!(j.is_finite() && j >= T::MIN_POSITIVE),
                );
            }

            #[test]
            fn composites() {
                assert_eq!(
                    call("empty composite", || Composite::<T>::new().section()),
                    Err(Error::ZeroArea)
                );
                let part = call("composite base section", || {
                    Rectangle::new(2.0 as T, 1.0).unwrap().section()
                })
                .unwrap();
                for (i, name) in ["dx", "dy", "angle", "weight"].into_iter().enumerate() {
                    for value in E {
                        let mut input = [0.0, 0.0, 0.0, 1.0];
                        input[i] = value;
                        let context = format!("Composite::add {input:?}");
                        let (result, c) = call(&context, || {
                            let mut c = Composite::new();
                            let r = c.add(&part, input[0], input[1], input[2], input[3]);
                            (r, c)
                        });
                        if !value.is_finite() || (i == 3 && value == 0.0) {
                            invalid(result, name);
                            assert_eq!(call(&context, || c.section()), Err(Error::ZeroArea));
                        } else {
                            result.unwrap();
                            match call(&context, || c.section()) {
                                Ok(s) => finite(s),
                                Err(Error::OutOfRange { .. } | Error::ZeroArea) => {}
                                other => panic!("{context}: {other:?}"),
                            }
                        }
                    }
                }
                let result = call("zero weighted area", || {
                    let mut c = Composite::new();
                    c.add(&part, 0.0, 0.0, 0.0, 1.0).unwrap();
                    c.add(&part, 0.0, 0.0, 0.0, -1.0).unwrap();
                    c.section()
                });
                assert_eq!(result, Err(Error::ZeroArea));
            }

            #[test]
            fn transforms() {
                for value in &E[..3] {
                    let value = *value;
                    let context = format!("transforms {value:?}");
                    let m = Moments {
                        ixx: 2.0 as T,
                        iyy: 1.0,
                        ixy: 0.5,
                    };
                    for i in 0..6 {
                        let mut a = [m.ixx, m.iyy, m.ixy, 1.0, 1.0, 1.0];
                        a[i] = value;
                        let shifted = call(&context, || {
                            shift(
                                Moments {
                                    ixx: a[0],
                                    iyy: a[1],
                                    ixy: a[2],
                                },
                                a[3],
                                a[4],
                                a[5],
                            )
                        });
                        let fields = [shifted.ixx, shifted.iyy, shifted.ixy];
                        for (field, actual) in fields.into_iter().enumerate() {
                            let affected = i == field
                                || i == 3
                                || (i == 4 && field != 0)
                                || (i == 5 && field != 1);
                            if !affected {
                                assert_eq!(actual, [3.0, 2.0, 1.5][field]);
                            } else if value.is_nan() {
                                assert!(actual.is_nan());
                            } else {
                                let expected = if (i == 4 && field == 1) || (i == 5 && field == 0) {
                                    T::INFINITY
                                } else {
                                    value
                                };
                                assert_eq!(actual, expected);
                            }
                        }
                    }
                    let r = call(&context, || rotate(m, value));
                    assert!([r.ixx, r.iyy, r.ixy].into_iter().all(T::is_nan));
                    for i in 0..3 {
                        let mut a = [m.ixx, m.iyy, m.ixy];
                        a[i] = value;
                        let bad = Moments {
                            ixx: a[0],
                            iyy: a[1],
                            ixy: a[2],
                        };
                        let r = call(&context, || rotate(bad, 0.5));
                        if value.is_nan() {
                            assert!([r.ixx, r.iyy, r.ixy].into_iter().all(T::is_nan));
                        } else if i == 2 {
                            assert_eq!(r.ixx, -value);
                            assert_eq!(r.iyy, value);
                            assert_eq!(r.ixy, value);
                        } else {
                            assert!(r.ixx.is_nan() || r.iyy.is_nan());
                            assert!(r.ixy.is_infinite());
                        }
                        let p = call(&context, || principal(bad));
                        if value.is_nan() {
                            assert!([p.i1, p.i2, p.theta].into_iter().all(T::is_nan));
                        } else if i == 2 {
                            assert_eq!((p.i1, p.i2), (T::INFINITY, T::NEG_INFINITY));
                            assert!(
                                (p.theta + value.signum() * std::$float::consts::FRAC_PI_4).abs()
                                    <= T::EPSILON
                            );
                        } else {
                            assert!(p.i1.is_nan() || p.i2.is_nan());
                            assert!(p.theta.is_finite());
                        }
                    }
                }
            }
        }
    };
}
edge_inputs!(double, f64);
edge_inputs!(single, f32);
