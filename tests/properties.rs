//! Deterministic section laws, independent of the generated reference fixtures.
use ricemath_sections::{Error, Float, Section, Shape};
use ricemath_sections::{
    angle_z::{Angle, ZShape},
    basic::{Circle, HollowCircle, Rectangle},
    channel_tee::{Channel, Tee},
    circular::{CircularSector, Semicircle},
    composite::Composite,
    hollow_box_ellipse::{Ellipse, HollowEllipse, HollowRectangle},
    i_shape::IShape,
    polygon::polygon,
    segment::CircularSegment,
    straight::{RegularPolygon, Trapezoid, Triangle},
    torsion::*,
    transform::{Moments, rotate, shift},
};

const CASES: usize = 200000;
const SEEDS: [u64; 8] = [
    0xe3cce4eb51edf3c1,
    0x6614606df125e8fb,
    0xd0ccfc78ec7f156d,
    0x696518fd95ebd5f1,
    0x67d0e4584720e46d,
    0x25cad87108f42395,
    0x733d6dab1797890f,
    0x81277460899fb379,
];
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        let [a, b, c, d, e, f, g, h] = (self.next() >> 11).to_be_bytes();
        let bits = f64::from(u32::from_be_bytes([a, b, c, d])) * 4_294_967_296.0
            + f64::from(u32::from_be_bytes([e, f, g, h]));
        lo + (hi - lo) * (bits / 9_007_199_254_740_992.0)
    }
    fn length<T: Float>(&mut self) -> T {
        T::from_f64(self.uniform(0.1, 10.0))
    }
    fn scale<T: Float>(&mut self) -> T {
        T::from_f64(2.0_f64.powi((self.next() % 9) as i32 - 4))
    }
}
#[derive(Debug)]
struct Case {
    seed: u64,
    index: usize,
    shape: &'static str,
}
impl Case {
    // k=64: fixture floor 32, doubled for two evaluations. Fixture scales apply:
    // ixy/polar, i2/i1, centroid/extents, r2 squared/r1 squared, conditioned theta.
    fn close<T: Float>(&self, field: &str, got: T, want: T, scale: T) {
        let error = (got.to_f64() - want.to_f64()).abs();
        let bound = 64.0 * T::EPSILON.to_f64() * scale.to_f64().abs();
        assert!(
            error <= bound,
            "shape={} seed={:#x} case={} {field}: got {got}, want {want}, error {error}, bound {bound}, tolerance units {}",
            self.shape,
            self.seed,
            self.index,
            error / bound
        );
    }
    fn value<T>(&self, value: Result<T, Error>) -> T {
        value.unwrap_or_else(|e| panic!("{self:?}: {e}"))
    }
}
fn cases(property: usize, mut run: impl FnMut(&mut Rng, &mut Case)) {
    let seed = SEEDS[property];
    let mut rng = Rng(seed);
    let mut count = 0;
    let mut case = Case {
        seed,
        index: 0,
        shape: "",
    };
    for index in 0..CASES {
        case.index = index;
        run(&mut rng, &mut case);
        count += 1;
    }
    assert!(count >= 2000, "seed {seed:#x}: only {count} cases");
}
fn section<T: Float>(shape: Result<impl Shape<T>, Error>) -> Result<Section<T>, Error> {
    shape.and_then(|s| s.section())
}
fn shapes<T: Float>(rng: &mut Rng, scale: T, c: &mut Case) -> Vec<(&'static str, Section<T>)> {
    let (b, h, d) = (
        rng.length::<T>() * scale,
        rng.length::<T>() * scale,
        rng.length::<T>() * scale,
    );
    let w = T::from_f64(rng.uniform(1.0, 10.0)) * scale;
    let depth = T::from_f64(rng.uniform(1.0, 10.0)) * scale;
    let limit = w.to_f64().min(depth.to_f64()) / scale.to_f64() * 0.4;
    let t = T::from_f64(rng.uniform(0.1, limit)) * scale;
    let a = T::from_f64(rng.uniform(0.1, core::f64::consts::PI));
    let apex = T::from_f64(rng.uniform(-1.0, 2.0)) * b;
    let n = 3 + (rng.next() % 30) as u32;
    let mut out = Vec::new();
    let mut add = |name, result| {
        c.shape = name;
        out.push((name, c.value(result)));
    };
    add("Rectangle", section(Rectangle::new(b, h)));
    add("Circle", section(Circle::new(d)));
    add("HollowCircle", section(HollowCircle::new(w, t)));
    add(
        "HollowRectangle",
        section(HollowRectangle::new(w, depth, t)),
    );
    add("Ellipse", section(Ellipse::new(b, h)));
    add(
        "HollowEllipse",
        section(HollowEllipse::new(w, depth, w - t, depth - t)),
    );
    add("Triangle", section(Triangle::new(b, h, apex)));
    add("Trapezoid", section(Trapezoid::new(b, d, h)));
    add("RegularPolygon", section(RegularPolygon::new(n, d)));
    add("CircularSector", section(CircularSector::new(d, a)));
    add("CircularSegment", section(CircularSegment::new(d, a)));
    add("Semicircle", section(Semicircle::new(d)));
    add("IShape", section(IShape::new(depth, w, t, w, t, t)));
    add("Channel", section(Channel::new(depth, w, t, t)));
    add("Tee", section(Tee::new(depth, w, t, t)));
    add("Angle", section(Angle::new(w, depth, t)));
    add("ZShape", section(ZShape::new(depth, w, t, t)));
    out
}
fn compare<T: Float>(c: &Case, got: Section<T>, want: Section<T>, s: T) {
    let (s2, s3, s4) = (s * s, s * s * s, s * s * s * s);
    let xscale = want.cx.abs() + want.c_left + want.c_right;
    let yscale = want.cy.abs() + want.c_bottom + want.c_top;
    for (name, y, o, factor, scale) in [
        ("area", got.area, want.area, s2, want.area),
        ("ixx", got.ixx, want.ixx, s4, want.ixx),
        ("iyy", got.iyy, want.iyy, s4, want.iyy),
        ("ixy", got.ixy, want.ixy, s4, want.polar),
        ("polar", got.polar, want.polar, s4, want.polar),
        ("i1", got.i1, want.i1, s4, want.i1),
        ("i2", got.i2, want.i2, s4, want.i1),
        ("cx", got.cx, want.cx, s, xscale),
        ("cy", got.cy, want.cy, s, yscale),
        ("rx", got.rx, want.rx, s, want.rx),
        ("ry", got.ry, want.ry, s, want.ry),
        ("r1", got.r1, want.r1, s, want.r1),
    ] {
        c.close(name, y, o * factor, scale * factor);
    }
    let (r2, r1) = (want.r2 * s, want.r1 * s);
    c.close("r2 squared", got.r2 * got.r2, r2 * r2, r1 * r1);
    for (name, y, o) in [
        ("c_left", got.c_left, want.c_left),
        ("c_right", got.c_right, want.c_right),
        ("c_bottom", got.c_bottom, want.c_bottom),
        ("c_top", got.c_top, want.c_top),
    ] {
        c.close(name, y, o * s, o * s);
    }
    for (name, y, o) in [
        ("zx_bottom", got.zx_bottom, want.zx_bottom),
        ("zx_top", got.zx_top, want.zx_top),
        ("zy_left", got.zy_left, want.zy_left),
        ("zy_right", got.zy_right, want.zy_right),
    ] {
        c.close(name, y, o * s3, o * s3);
    }
    if want.i1 != want.i2 {
        let pi = T::PI.to_f64();
        let delta = (got.theta.to_f64() - want.theta.to_f64() + pi / 2.0).rem_euclid(pi) - pi / 2.0;
        let scale = T::ONE + (want.i1 + want.i2) / (want.i1 - want.i2);
        c.close("theta", T::from_f64(delta), T::ZERO, scale);
    }
}
fn moments<T: Float>(s: Section<T>) -> Moments<T> {
    Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: s.ixy,
    }
}
// length_scaling: dimensional homogeneity gives powers L, L^2, L^3 and L^4.
fn length_scaling<T: Float>() {
    cases(0, |rng, c| {
        let s = rng.scale();
        let mut replay = Rng(rng.0);
        let normal = shapes(rng, T::ONE, c);
        let scaled = shapes(&mut replay, s, c);
        for ((name, want), (_, got)) in normal.into_iter().zip(scaled) {
            c.shape = name;
            compare(c, got, want, s);
            for (y, o) in [(got.zpx, want.zpx), (got.zpy, want.zpy)] {
                assert_eq!(y.is_some(), o.is_some(), "{c:?} plastic availability");
                if let (Some(y), Some(o)) = (y, o) {
                    c.close("plastic", y, o * s * s * s, o * s * s * s);
                }
            }
        }
    });
}
// principal_invariants: eigenvalues preserve the tensor's trace and determinant.
fn principal_invariants<T: Float>() {
    cases(1, |rng, c| {
        for (name, s) in shapes(rng, T::ONE, c) {
            c.shape = name;
            c.close("trace", s.i1 + s.i2, s.ixx + s.iyy, s.polar);
            c.close(
                "determinant",
                s.i1 * s.i2,
                s.ixx * s.iyy - s.ixy * s.ixy,
                s.i1 * s.i1,
            );
            assert!(s.i1 >= s.i2, "{c:?} principal ordering");
            c.close("polar", s.polar, s.ixx + s.iyy, s.polar);
        }
    });
}
// rotate_keeps_invariants: an orthogonal change of axes preserves trace/determinant.
fn rotate_keeps_invariants<T: Float>() {
    cases(2, |rng, c| {
        let a = T::from_f64(rng.uniform(-core::f64::consts::PI, core::f64::consts::PI));
        for (name, s) in shapes(rng, T::ONE, c) {
            c.shape = name;
            let m = moments(s);
            let r = rotate(m, a);
            c.close("trace", r.ixx + r.iyy, s.polar, s.polar);
            c.close(
                "determinant",
                r.ixx * r.iyy - r.ixy * r.ixy,
                m.ixx * m.iyy - m.ixy * m.ixy,
                s.i1 * s.i1,
            );
            let back = rotate(r, -a);
            for (y, o) in [(back.ixx, m.ixx), (back.iyy, m.iyy), (back.ixy, m.ixy)] {
                c.close("inverse rotation", y, o, s.polar);
            }
        }
    });
}
// shift_round_trip: parallel-axis terms add area times squared/cross offsets.
fn shift_round_trip<T: Float>() {
    cases(3, |rng, c| {
        for (name, s) in shapes(rng, T::ONE, c) {
            c.shape = name;
            let dx = T::from_f64(rng.uniform(-0.1, 0.1)) * s.rx;
            let dy = T::from_f64(rng.uniform(-0.1, 0.1)) * s.ry;
            let m = moments(s);
            check_shift_round_trip(c, m, s.area, dx, dy);
        }
    });
}
fn check_shift_round_trip<T: Float>(c: &Case, m: Moments<T>, area: T, dx: T, dy: T) {
    let r = shift(m, area, dx, dy);
    // Negative area subtracts the parallel-axis terms at the same offsets.
    let back = shift(r, -area, dx, dy);
    // spec/shift.yaml defines addition: "ixx + A dy^2; iyy + A dx^2;
    // ixy + A dx dy". Subtracting the same terms cannot recover bits lost
    // in that addition. Scale the inverse check by the shifted moments,
    // where rounding occurs, rather than the smaller centroidal moments.
    c.close("shift round trip ixx", back.ixx, m.ixx, m.ixx);
    c.close("shift round trip iyy", back.iyy, m.iyy, m.iyy);
    c.close("shift round trip ixy", back.ixy, m.ixy, m.ixx + m.iyy);
    c.close("parallel ixx", r.ixx, m.ixx + area * dy * dy, r.ixx);
    c.close("parallel iyy", r.iyy, m.iyy + area * dx * dx, r.iyy);
    c.close("parallel ixy", r.ixy, m.ixy + area * dx * dy, r.ixx + r.iyy);
}

// Given the reported Triangle inputs, when shifted out and back, then the
// round-trip law accounts for rounding at the shifted moment's magnitude.
#[test]
fn shift_round_trip_cancellation_f32() {
    let c = Case {
        seed: 0xc148_9c8c_0ba4_a249,
        index: 87030,
        shape: "Triangle",
    };
    check_shift_round_trip(
        &c,
        Moments {
            ixx: f32::from_bits(0x39b0_1293),
            iyy: f32::from_bits(0x4100_07e0),
            ixy: f32::from_bits(0xbd37_0cc3),
        },
        f32::from_bits(0x3f05_c286),
        f32::from_bits(0x3aea_55b7),
        f32::from_bits(0x3ec5_752a),
    );
}

#[test]
fn shift_round_trip_cancellation_f64() {
    let c = Case {
        seed: 0x6965_18fd_95eb_d5f1,
        index: 15875,
        shape: "Triangle",
    };
    check_shift_round_trip(
        &c,
        Moments {
            ixx: f64::from_bits(0x3f35_0163_4fad_049c),
            iyy: f64::from_bits(0x401b_f22b_356d_25ef),
            ixy: f64::from_bits(0x3fa4_8d18_17ab_b8ff),
        },
        f64::from_bits(0x3fe0_54d4_e567_7846),
        f64::from_bits(0xbf5b_6547_ddad_6bbd),
        f64::from_bits(0xbfd6_ad78_cff8_36e7),
    );
}

// polygon_matches_closed_form: boundary integrals describe the same area;
// winding, start vertex and origin do not change centroidal geometry.
fn polygon_matches_closed_form<T: Float>() {
    cases(4, |rng, c| {
        let (b, h) = (rng.length::<T>(), rng.length::<T>());
        let apex = T::from_f64(rng.uniform(0.0, 1.0)) * b;
        let dx = T::from_f64(rng.uniform(-0.25, 0.25)) * b;
        let dy = T::from_f64(rng.uniform(-0.25, 0.25)) * h;
        let z = T::ZERO;
        let rectangle = c.value(Rectangle::new(b, h).and_then(|s| s.section()));
        let triangle = c.value(Triangle::new(b, h, apex).and_then(|s| s.section()));
        for (name, mut vertices, section) in [
            ("Rectangle", vec![[z, z], [b, z], [b, h], [z, h]], rectangle),
            ("Triangle", vec![[z, z], [b, z], [apex, h]], triangle),
        ] {
            c.shape = name;
            for _ in 0..2 {
                for _ in 0..vertices.len() {
                    compare(c, c.value(polygon(&vertices)), section, T::ONE);
                    vertices.rotate_left(1);
                }
                vertices.reverse();
            }
            for v in &mut vertices {
                v[0] += dx;
                v[1] += dy;
            }
            let mut moved = section;
            moved.cx += dx;
            moved.cy += dy;
            compare(c, c.value(polygon(&vertices)), moved, T::ONE);
        }
    });
}
// regular_polygon_limit: sin(x)/x and the inertia factor converge quadratically;
// at n=512 their leading relative errors are below 1e-4.
fn regular_polygon_limit<T: Float>() {
    cases(5, |rng, c| {
        c.shape = "RegularPolygon/Circle";
        let r = rng.length::<T>();
        let p = c.value(RegularPolygon::new(512, r).and_then(|s| s.section()));
        let circle = c.value(Circle::new(r + r).and_then(|s| s.section()));
        for (y, o) in [(p.area, circle.area), (p.ixx, circle.ixx)] {
            assert!(
                (y - o).abs() <= T::from_f64(1e-4) * o,
                "{c:?} polygon limit: {y} vs {o}"
            );
        }
    });
}
// torsion_laws: circular J equals polar inertia; rectangle axes are interchangeable;
// removing a vanishing hole gives a solid circle, and every J has dimension L^4.
fn torsion_laws<T: Float>() {
    cases(6, |rng, c| {
        let (w, h) = (rng.length::<T>(), rng.length::<T>());
        let s = rng.scale::<T>();
        let j = c.value(torsion_circle(w));
        c.shape = "Circle";
        c.close(
            "J=polar",
            j,
            c.value(Circle::new(w).and_then(|s| s.section())).polar,
            j,
        );
        c.shape = "HollowCircle";
        // Representable in both types; the remaining hole changes J by about 2^-80.
        let t = w / T::TWO * T::from_f64(1.0 - 2.0_f64.powi(-20));
        c.close("solid limit", c.value(torsion_hollow_circle(w, t)), j, j);
        c.shape = "Rectangle";
        let j = c.value(torsion_rectangle(w, h));
        c.close("axis symmetry", c.value(torsion_rectangle(h, w)), j, j);
        for ((name, y), (_, o)) in torsions(w * s, h * s).into_iter().zip(torsions(w, h)) {
            c.shape = name;
            let expected = c.value(o) * s * s * s * s;
            c.close("J scaling", c.value(y), expected, expected);
        }
    });
}
fn torsions<T: Float>(w: T, h: T) -> [(&'static str, Result<T, Error>); 7] {
    [
        ("Circle", torsion_circle(w)),
        (
            "HollowCircle",
            torsion_hollow_circle(w, w / T::from_f64(8.0)),
        ),
        ("Ellipse", torsion_ellipse(w, h)),
        ("Triangle", torsion_equilateral_triangle(w)),
        ("Rectangle", torsion_rectangle(w, h)),
        ("ClosedTube", torsion_thin_wall_closed(w * h, &[[w, h]])),
        ("OpenSection", torsion_thin_wall_open_approx(&[[w, h]])),
    ]
}
// composite_of_halves: integration is additive for two disjoint rectangle halves.
fn composite_of_halves<T: Float>() {
    cases(7, |rng, c| {
        c.shape = "Composite/Rectangle";
        let (w, h) = (rng.length::<T>(), rng.length::<T>());
        let half = c.value(Rectangle::new(w / T::TWO, h).and_then(|s| s.section()));
        let whole = c.value(Rectangle::new(w, h).and_then(|s| s.section()));
        let mut composite = Composite::new();
        c.value(composite.add(&half, T::ZERO, T::ZERO, T::ZERO, T::ONE));
        c.value(composite.add(&half, w / T::TWO, T::ZERO, T::ZERO, T::ONE));
        compare(c, c.value(composite.section()), whole, T::ONE);
    });
}
macro_rules! properties {
    ($($property:ident),+ $(,)?) => {
        mod f64_laws { $(#[test] fn $property() { super::$property::<f64>(); })+ }
        mod f32_laws { $(#[test] fn $property() { super::$property::<f32>(); })+ }
    };
}
properties!(
    length_scaling,
    principal_invariants,
    rotate_keeps_invariants,
    shift_round_trip,
    polygon_matches_closed_form,
    regular_polygon_limit,
    torsion_laws,
    composite_of_halves
);
