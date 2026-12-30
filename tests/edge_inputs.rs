//! Special floating-point inputs must return documented results without unwinding.
use core::panic::UnwindSafe;
use ricemath_sections::{Error, Section, Shape};
use std::panic::catch_unwind;
fn call<R>(context: &str, f: impl FnOnce() -> R + UnwindSafe) -> R {
    catch_unwind(f).unwrap_or_else(|_| panic!("panicked: {context}"))
}
fn invalid<R: core::fmt::Debug>(result: &Result<R, Error>, name: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        "expected InvalidInput({name}), got {result:?}"
    );
}
macro_rules! edge_inputs {
    (@shape $offset:expr; $ctor:path; $($name:ident = $value:expr),+) => {
        shape(stringify!($ctor), [$(stringify!($name)),+], [$($value),+], $offset,
            |[$($name),+]| $ctor($($name),+));
    };
    (@torsion $ctor:path; $($name:ident = $value:expr),+) => {
        args(stringify!($ctor), [$(stringify!($name)),+], [$($value),+], None,
            |[$($name),+]| $ctor($($name),+),
            |j| assert!(j.is_finite() && j >= T::MIN_POSITIVE));
    };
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
                    &[s.area, s.cx, s.cy, s.ixx, s.iyy, s.ixy][..],
                    &[s.polar, s.i1, s.i2, s.theta, s.rx, s.ry][..],
                    &[s.r1, s.r2, s.c_left, s.c_right, s.c_bottom, s.c_top][..],
                    &[s.zx_bottom, s.zx_top, s.zy_left, s.zy_right][..],
                ];
                assert!(fields.into_iter().flatten().copied().chain(s.zpx).chain(s.zpy)
                    .all(T::is_finite), "nonfinite section: {s:?}");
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
                let item = item.replace(' ', "");
                match item.as_str() {
                    "HollowCircle::new" | "torsion_hollow_circle" if 2.0 * a[1] >= a[0] => {
                        Some("thickness")
                    }
                    "HollowRectangle::new" if 2.0 * a[2] >= a[0] || 2.0 * a[2] >= a[1] => {
                        Some("thickness")
                    }
                    "HollowEllipse::new" if a[2] >= a[0] => Some("inner_width"),
                    "HollowEllipse::new" if a[3] >= a[1] => Some("inner_height"),
                    "CircularSector::new" | "CircularSegment::new"
                        if a[1] > core::$float::consts::PI =>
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
            fn args<R: core::fmt::Debug, const N: usize>(
                item: &str,
                names: [&str; N],
                base: [T; N],
                offset: Option<usize>,
                f: impl Fn([T; N]) -> Result<R, Error> + core::panic::RefUnwindSafe,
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
                            invalid(&result, names[i]);
                        } else if let Some(name) = relation(item, &input) {
                            invalid(&result, name);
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
            fn shape<S: Shape<T> + core::fmt::Debug + core::panic::RefUnwindSafe, const N: usize>(
                item: &str,
                names: [&str; N],
                base: [T; N],
                offset: Option<usize>,
                f: impl Fn([T; N]) -> Result<S, Error> + core::panic::RefUnwindSafe,
            ) {
                args(item, names, base, offset, f, |s| {
                    section(call(&format!("{item}.section on {s:?}"), || s.section()));
                });
            }
            #[test]
            fn constructors() {
                edge_inputs!(@shape None; Rectangle::new; width=2.0, height=1.0);
                edge_inputs!(@shape None; Circle::new; diameter=2.0);
                edge_inputs!(@shape None; HollowCircle::new; diameter=4.0, thickness=0.5);
                edge_inputs!(@shape None; HollowRectangle::new; width=4.0, height=6.0, thickness=0.5);
                edge_inputs!(@shape None; Ellipse::new; width=4.0, height=2.0);
                edge_inputs!(@shape None; HollowEllipse::new; width=4.0, height=6.0, inner_width=2.0, inner_height=3.0);
                edge_inputs!(@shape Some(2); Triangle::new; base=4.0, height=3.0, apex_offset=2.0);
                edge_inputs!(@shape None; Trapezoid::new; bottom_width=4.0, top_width=2.0, height=3.0);
                edge_inputs!(@shape None; CircularSector::new; radius=2.0, half_angle=1.0);
                edge_inputs!(@shape None; CircularSegment::new; radius=2.0, half_angle=1.0);
                edge_inputs!(@shape None; Semicircle::new; diameter=2.0);
                edge_inputs!(@shape None; IShape::new; depth=10.0, top_width=6.0, top_thickness=1.0, bottom_width=4.0, bottom_thickness=0.5, web_thickness=0.5);
                edge_inputs!(@shape None; IShape::symmetric; depth=10.0, flange_width=6.0, flange_thickness=1.0, web_thickness=0.5);
                edge_inputs!(@shape None; Channel::new; depth=10.0, flange_width=4.0, flange_thickness=1.0, web_thickness=0.5);
                edge_inputs!(@shape None; Tee::new; depth=10.0, flange_width=4.0, flange_thickness=1.0, web_thickness=0.5);
                edge_inputs!(@shape None; Angle::new; leg_x=4.0, leg_y=3.0, thickness=0.5);
                edge_inputs!(@shape None; Angle::equal; leg=4.0, thickness=0.5);
                edge_inputs!(@shape None; ZShape::new; depth=10.0, flange_width=4.0, flange_thickness=1.0, web_thickness=0.5);
                shape("RegularPolygon::new", ["circumradius"], [2.0], None, |a| {
                    RegularPolygon::new(4, a[0])
                });
            }
            #[test]
            fn torsion_arguments() {
                edge_inputs!(@torsion torsion_circle; diameter=2.0);
                edge_inputs!(@torsion torsion_ellipse; width=4.0, height=2.0);
                edge_inputs!(@torsion torsion_equilateral_triangle; side=2.0);
                edge_inputs!(@torsion torsion_hollow_circle; diameter=4.0, thickness=0.5);
                edge_inputs!(@torsion torsion_rectangle; width=4.0, height=2.0);
            }
            #[test]
            fn side_counts() {
                for sides in [0, 1, 2] {
                    invalid(
                        &call(&format!("RegularPolygon::new({sides})"), || {
                            RegularPolygon::<T>::new(sides, 1.0)
                        }),
                        "sides",
                    );
                }
                let p = call("RegularPolygon::new(u32::MAX)", || {
                    RegularPolygon::<T>::new(u32::MAX, 1.0)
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
                            invalid(&call(&context, || polygon(&v)), "vertices");
                            invalid(&call(&context, || polygon_plastic(&v)), "vertices");
                        }
                    }
                }
                invalid(
                    &call("closed empty", || torsion_thin_wall_closed::<T>(1.0, &[])),
                    "segments",
                );
                invalid(
                    &call("open empty", || torsion_thin_wall_open_approx::<T>(&[])),
                    "segments",
                );
                for axis in 0..2 {
                    for value in E {
                        let mut segments: [[T; 2]; 1] = [[2.0, 0.1]];
                        segments[0][axis] = value;
                        let context = format!("segments {segments:?}");
                        let closed = call(&context, || torsion_thin_wall_closed(1.0, &segments));
                        let open = call(&context, || torsion_thin_wall_open_approx(&segments));
                        for result in [closed, open] {
                            if !value.is_finite() || value <= 0.0 {
                                invalid(&result, "segments");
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
                    Rectangle::<T>::new(2.0, 1.0).unwrap().section()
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
                            invalid(&result, name);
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
                    let m = Moments::<T> {
                        ixx: 2.0,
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
                                (p.theta + value.signum() * core::$float::consts::FRAC_PI_4).abs()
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

/// Second-form constructors and methods (`filleted`, `tapered`, `rounded`, `annular`, `symmetric_*`,
/// the shear centres, the warping constants and the mesh functions): a special value in any argument
/// gives `Ok` with finite results or an `Err`, and never a panic.
mod constructors_and_methods {
    use super::*;
    use ricemath_sections::batch::batch_kernel;
    use ricemath_sections::fem::{
        fem_work_len, shear_areas_cowper, shear_areas_pilkey, shear_centre_trefftz, shear_work_len,
        torsion_constant_fem, warping_constant_fem,
    };
    use ricemath_sections::{Angle, Channel, CircularSector, HollowRectangle, IShape, Tee, ZShape};

    const E: [f64; 8] = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::MAX,
        -f64::MAX,
    ];

    /// Run `f` with each special value in each argument place of `base`.
    fn each<const N: usize>(name: &str, base: [f64; N], f: impl Fn([f64; N]) + Copy) {
        call(name, core::panic::AssertUnwindSafe(|| f(base)));
        for i in 0..N {
            for value in E {
                let mut a = base;
                a[i] = value;
                call(
                    &format!("{name} arg {i} = {value:?}"),
                    core::panic::AssertUnwindSafe(|| f(a)),
                );
            }
        }
    }

    fn check<S: Shape<f64>>(r: Result<S, Error>) {
        if let Ok(shape) = r {
            if let Ok(s) = shape.section() {
                assert!([s.area, s.ixx, s.iyy].into_iter().all(f64::is_finite));
            }
        }
    }

    fn finite(values: &[f64]) {
        let _ = values.iter().all(|v| v.is_finite());
    }

    #[test]
    fn filleted_tapered_rounded_annular_and_symmetric_forms_do_not_panic() {
        each("Angle::filleted", [50.0, 40.0, 5.0, 4.0], |a| {
            check(Angle::filleted(a[0], a[1], a[2], a[3]));
        });
        each("Channel::filleted", [100.0, 50.0, 8.0, 5.0, 6.0], |a| {
            check(Channel::filleted(a[0], a[1], a[2], a[3], a[4]));
        });
        each("Channel::tapered", [100.0, 50.0, 8.0, 5.0, 0.08], |a| {
            check(Channel::tapered(a[0], a[1], a[2], a[3], a[4]));
        });
        each("Tee::filleted", [100.0, 50.0, 8.0, 5.0, 6.0], |a| {
            check(Tee::filleted(a[0], a[1], a[2], a[3], a[4]));
        });
        each(
            "IShape::symmetric_filleted",
            [100.0, 50.0, 8.0, 5.0, 6.0],
            |a| {
                check(IShape::symmetric_filleted(a[0], a[1], a[2], a[3], a[4]));
            },
        );
        each(
            "IShape::symmetric_tapered",
            [100.0, 50.0, 8.0, 5.0, 0.08],
            |a| {
                check(IShape::symmetric_tapered(a[0], a[1], a[2], a[3], a[4]));
            },
        );
        each("HollowRectangle::rounded", [60.0, 40.0, 4.0, 8.0], |a| {
            check(HollowRectangle::rounded(a[0], a[1], a[2], a[3]));
        });
        each("CircularSector::annular", [20.0, 10.0, 0.7], |a| {
            check(CircularSector::annular(a[0], a[1], a[2]));
        });
    }

    #[test]
    fn shear_centres_and_warping_constants_do_not_panic() {
        each("Angle shear_centre", [50.0, 40.0, 5.0], |a| {
            if let Ok(s) = Angle::new(a[0], a[1], a[2]) {
                finite(&s.shear_centre());
            }
        });
        each("ZShape shear_centre", [50.0, 40.0, 5.0, 4.0], |a| {
            if let Ok(s) = ZShape::new(a[0], a[1], a[2], a[3]) {
                finite(&s.shear_centre());
                finite(&[s.warping_constant()]);
            }
        });
        each("Channel", [100.0, 50.0, 8.0, 5.0], |a| {
            if let Ok(s) = Channel::new(a[0], a[1], a[2], a[3]) {
                finite(&[s.shear_centre_x(), s.warping_constant()]);
            }
        });
        each("Tee", [100.0, 50.0, 8.0, 5.0], |a| {
            if let Ok(s) = Tee::new(a[0], a[1], a[2], a[3]) {
                finite(&[s.shear_centre_y()]);
            }
        });
        each("IShape", [100.0, 50.0, 8.0, 5.0], |a| {
            if let Ok(s) = IShape::symmetric(a[0], a[1], a[2], a[3]) {
                finite(&[s.shear_centre_y(), s.warping_constant()]);
            }
        });
    }

    #[test]
    fn mesh_functions_and_work_lengths_do_not_panic() {
        for nodes in [0, 1, 3, usize::MAX / 64] {
            let _ = call("work_len", || (fem_work_len(nodes), shear_work_len(nodes)));
        }
        each("mesh", [0.0, 1.0, 0.0, 1.0, 0.3], |a| {
            let nodes = [[0.0, 0.0], [a[1], a[0]], [a[2], a[3]]];
            let triangles = [[0, 1, 2]];
            let mut work = vec![0.0; fem_work_len(3).max(shear_work_len(3))];
            let _ = torsion_constant_fem(&nodes, &triangles, &mut work);
            let _ = warping_constant_fem(&nodes, &triangles, &mut work);
            let _ = shear_centre_trefftz(&nodes, &triangles, &mut work);
            let _ = shear_areas_pilkey(&nodes, &triangles, a[4], &mut work);
            let _ = shear_areas_cowper(&nodes, &triangles, a[4], &mut work);
        });
        // A work slice that is too short is an error, not a panic.
        let mut short = [0.0; 1];
        let nodes = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert!(torsion_constant_fem(&nodes, &[[0, 1, 2]], &mut short).is_err());
    }

    #[test]
    fn the_batch_kernel_name_is_known() {
        assert!(["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&batch_kernel()));
    }
}
