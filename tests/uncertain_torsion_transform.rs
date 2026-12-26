//! Tests of the uncertain forms of `torsion` and `transform` (`_u` and `_propagate`).
//!
//! Given / When / Then criteria of the row SECTIONS-UNCERTAIN-02-RUST-U-FUNCTIONS:
//! - reference: Given `tests/data/uncertain_reference.tsv`, When replayed, Then each gradient
//!   agrees with the mpmath value (relative 1e-9).
//! - bits: Given any point, When `_u` runs, Then the value bits are the plain bits and exact
//!   inputs give `std_dev` 0.
//! - `near_limit`: Given a nominal point within 2 `std_dev` of a limit or corner, When `_u` runs,
//!   Then the result has the warning, and at the corner `std_dev` >= 0.99 x Monte Carlo.
//! - jump: no function of this part has a jump; the one-output corner test shows the error
//!   path of a refused matrix and a bad `std_dev` instead.
use ricemath_sections::torsion::{
    torsion_circle, torsion_circle_propagate, torsion_circle_u, torsion_ellipse,
    torsion_ellipse_propagate, torsion_ellipse_u, torsion_equilateral_triangle,
    torsion_equilateral_triangle_u, torsion_hollow_circle, torsion_hollow_circle_propagate,
    torsion_hollow_circle_u, torsion_rectangle, torsion_rectangle_propagate, torsion_rectangle_u,
};
use ricemath_sections::transform::{
    Moments, rotate, rotate_propagate, rotate_u, shift, shift_propagate, shift_u,
};
use ricemath_sections::uncertain::{Measured, UncertainError, WarningKind};

type R = Result<(), Box<dyn core::error::Error>>;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

fn m(v: f64, s: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(v, s)?)
}

#[test]
fn reference_table_agrees() -> R {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_reference.tsv"
    ))?;
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = f[2].split(',').map(str::parse).collect::<Result<_, _>>()?;
        let want: Vec<f64> = f[3].split(',').map(str::parse).collect::<Result<_, _>>()?;
        let got: Vec<f64> = match (f[0], f[1]) {
            ("torsion_circle", _) => torsion_circle_propagate([x[0]], [0.0], None)?
                .gradient
                .to_vec(),
            ("torsion_hollow_circle", _) => {
                torsion_hollow_circle_propagate([x[0], x[1]], [0.0; 2], None)?
                    .gradient
                    .to_vec()
            }
            ("torsion_ellipse", _) => torsion_ellipse_propagate([x[0], x[1]], [0.0; 2], None)?
                .gradient
                .to_vec(),
            ("torsion_equilateral_triangle", _) => {
                ricemath_sections::torsion::torsion_equilateral_triangle_propagate(
                    [x[0]],
                    [0.0],
                    None,
                )?
                .gradient
                .to_vec()
            }
            ("torsion_rectangle", _) => torsion_rectangle_propagate([x[0], x[1]], [0.0; 2], None)?
                .gradient
                .to_vec(),
            ("shift", o) => {
                let g =
                    shift_propagate([x[0], x[1], x[2], x[3], x[4], x[5]], [0.0; 6], None)?.gradient;
                g[["ixx", "iyy", "ixy"]
                    .iter()
                    .position(|n| *n == o)
                    .ok_or("output")?]
                .to_vec()
            }
            ("rotate", o) => {
                let g = rotate_propagate([x[0], x[1], x[2], x[3]], [0.0; 4], None)?.gradient;
                g[["ixx", "iyy", "ixy"]
                    .iter()
                    .position(|n| *n == o)
                    .ok_or("output")?]
                .to_vec()
            }
            (n, _) => return Err(format!("unknown function {n}").into()),
        };
        assert_eq!(got.len(), want.len(), "{line}");
        let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (g, w) in got.iter().zip(&want) {
            // relative 1e-9 of the entry, or of the largest entry when the entry is 0
            assert!(
                close(*g, *w, 1e-9) || (g - w).abs() <= 1e-9 * scale,
                "{line}: got {g}, want {w}"
            );
        }
        rows += 1;
    }
    assert!(rows >= 30);
    Ok(())
}

#[test]
fn value_has_the_plain_bits_and_exact_inputs_give_zero() -> R {
    let r = torsion_rectangle_u(m(6.0, 0.0)?, m(4.0, 0.0)?)?;
    assert_eq!(
        r.value.to_bits(),
        torsion_rectangle(6.0_f64, 4.0)?.to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let c = torsion_circle_u(Measured::exact(7.0_f32))?;
    assert_eq!(c.value.to_bits(), torsion_circle(7.0_f32)?.to_bits());
    assert_eq!(c.std_dev, 0.0);
    let h = torsion_hollow_circle_u(m(10.0, 0.2)?, m(1.0, 0.1)?)?;
    assert_eq!(
        h.value.to_bits(),
        torsion_hollow_circle(10.0_f64, 1.0)?.to_bits()
    );
    let e = torsion_ellipse_u(m(6.0, 0.1)?, m(4.0, 0.1)?)?;
    assert_eq!(e.value.to_bits(), torsion_ellipse(6.0_f64, 4.0)?.to_bits());
    let t = torsion_equilateral_triangle_u(m(3.0, 0.1)?)?;
    assert_eq!(
        t.value.to_bits(),
        torsion_equilateral_triangle(3.0_f64)?.to_bits()
    );
    let mo = Moments {
        ixx: 5.0_f64,
        iyy: 2.0,
        ixy: 0.5,
    };
    let s = shift_u(
        m(5.0, 0.1)?,
        m(2.0, 0.0)?,
        m(0.5, 0.0)?,
        m(3.0, 0.1)?,
        m(1.0, 0.0)?,
        m(2.0, 0.0)?,
    )?;
    let sp = shift(mo, 3.0, 1.0, 2.0);
    assert_eq!(s.ixx?.value.to_bits(), sp.ixx.to_bits());
    assert!(s.iyy?.std_dev > 0.0);
    for angle in [0.0, 0.3] {
        let r = rotate_u(m(5.0, 0.0)?, m(2.0, 0.0)?, m(0.5, 0.0)?, m(angle, 0.0)?)?;
        let p = rotate(mo, angle);
        assert_eq!(r.ixx?.value.to_bits(), p.ixx.to_bits());
        assert_eq!(r.iyy?.value.to_bits(), p.iyy.to_bits());
        assert_eq!(r.ixy?.value.to_bits(), p.ixy.to_bits());
        assert_eq!(
            (r.ixx?.std_dev, r.iyy?.std_dev, r.ixy?.std_dev),
            (0.0, 0.0, 0.0)
        );
    }
    Ok(())
}

#[test]
fn errors_are_the_plain_errors_or_name_std_dev() -> R {
    assert!(matches!(
        torsion_circle_u(m(-1.0, 0.1)?),
        Err(UncertainError::Plain(
            ricemath_sections::Error::InvalidInput { .. }
        ))
    ));
    assert!(matches!(
        torsion_hollow_circle_u(m(2.0, 0.1)?, m(1.0, 0.1)?),
        Err(UncertainError::Plain(_))
    ));
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let e = Measured::new(1.0_f64, bad).err().ok_or("accepted")?;
        assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    }
    let e = torsion_ellipse_propagate([2.0_f64, 3.0], [0.1, -0.1], None)
        .err()
        .ok_or("accepted")?;
    assert_eq!(
        e.to_string(),
        "std_dev of input `height` is negative, infinite or NaN"
    );
    // matrices that are refused
    let asym = [[1.0, 0.5], [0.2, 1.0]];
    let diag = [[2.0, 0.0], [0.0, 1.0]];
    let indef = [[1.0, 2.0], [2.0, 1.0]];
    for (mat, text) in [
        (asym, "correlation matrix is not symmetric"),
        (diag, "correlation matrix has a diagonal other than 1"),
        (indef, "correlation matrix is not positive semidefinite"),
    ] {
        let e = torsion_ellipse_propagate([2.0_f64, 3.0], [0.1, 0.1], Some(&mat))
            .err()
            .ok_or("accepted")?;
        assert_eq!(e.to_string(), text);
    }
    let ok = [[1.0, 1.0], [1.0, 1.0]]; // semidefinite, rank 1: accepted
    let _ = torsion_ellipse_propagate([2.0_f64, 3.0], [0.1, 0.1], Some(&ok))?;
    Ok(())
}

#[test]
fn near_limit_names_the_input() -> R {
    let w = |r: ricemath_sections::uncertain::Uncertain<f64>| r.warning.map(|w| (w.kind, w.input));
    assert_eq!(
        w(torsion_circle_u(m(1.0, 0.5)?)?),
        Some((WarningKind::NearLimit, "diameter"))
    );
    assert_eq!(w(torsion_circle_u(m(1.0, 0.1)?)?), None);
    assert_eq!(
        w(torsion_equilateral_triangle_u(m(1.0, 0.5)?)?),
        Some((WarningKind::NearLimit, "side"))
    );
    assert_eq!(
        w(torsion_ellipse_u(m(1.0, 0.5)?, m(5.0, 0.1)?)?),
        Some((WarningKind::NearLimit, "width"))
    );
    assert_eq!(
        w(torsion_ellipse_u(m(5.0, 0.1)?, m(1.0, 0.5)?)?),
        Some((WarningKind::NearLimit, "height"))
    );
    assert_eq!(
        w(torsion_hollow_circle_u(m(1.0, 0.5)?, m(0.1, 0.01)?)?),
        Some((WarningKind::NearLimit, "diameter"))
    );
    assert_eq!(
        w(torsion_hollow_circle_u(m(10.0, 0.1)?, m(0.1, 0.05)?)?),
        Some((WarningKind::NearLimit, "thickness"))
    );
    // wall close to half the diameter: 4.9 + 2 x 0.1 > 5
    assert_eq!(
        w(torsion_hollow_circle_u(m(10.0, 0.0)?, m(4.9, 0.1)?)?),
        Some((WarningKind::NearLimit, "thickness"))
    );
    assert_eq!(
        w(torsion_hollow_circle_u(m(10.0, 0.0)?, m(4.0, 0.1)?)?),
        None
    );
    assert_eq!(
        w(torsion_rectangle_u(m(1.0, 0.5)?, m(5.0, 0.1)?)?),
        Some((WarningKind::NearLimit, "width"))
    );
    assert_eq!(
        w(torsion_rectangle_u(m(5.0, 0.1)?, m(1.0, 0.5)?)?),
        Some((WarningKind::NearLimit, "height"))
    );
    let text = torsion_circle_u(m(1.0, 0.5)?)?.to_string();
    assert!(text.ends_with("(warning: near_limit: diameter)"), "{text}");
    Ok(())
}

/// A fixed-seed generator of standard normal numbers.
struct Normal(u64);
impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// The sample standard deviation of `f` of two inputs with correlation `rho`.
fn monte_carlo(x: [f64; 2], s: [f64; 2], rho: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
    let mut rng = Normal(0x9e37_79b9_7f4a_7c15);
    let n = 40_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let (z1, z2) = (rng.next(), rng.next());
        let y = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
        let v = f(x[0] + s[0] * z1, x[1] + s[1] * y);
        sum += v;
        sum2 += v * v;
    }
    let mean = sum / f64::from(n);
    ((sum2 / f64::from(n) - mean * mean) * f64::from(n) / f64::from(n - 1)).sqrt()
}

#[test]
fn monte_carlo_agrees_for_five_functions() -> R {
    // circle (one input, as a function of the first)
    let c = torsion_circle_u(m(20.0, 0.2)?)?;
    let mc = monte_carlo([20.0, 0.0], [0.2, 0.0], 0.0, |a, _| {
        torsion_circle(a).unwrap_or(f64::NAN)
    });
    assert!(close(c.std_dev, mc, 0.03), "circle {} {mc}", c.std_dev);
    let t = torsion_equilateral_triangle_u(m(8.0, 0.1)?)?;
    let mc = monte_carlo([8.0, 0.0], [0.1, 0.0], 0.0, |a, _| {
        torsion_equilateral_triangle(a).unwrap_or(f64::NAN)
    });
    assert!(close(t.std_dev, mc, 0.03), "triangle {} {mc}", t.std_dev);
    // hollow circle, correlated (rho 0.8)
    let corr = [[1.0, 0.8], [0.8, 1.0]];
    let h = torsion_hollow_circle_propagate([20.0_f64, 2.0], [0.2, 0.05], Some(&corr))?.output;
    let mc = monte_carlo([20.0, 2.0], [0.2, 0.05], 0.8, |a, b| {
        torsion_hollow_circle(a, b).unwrap_or(f64::NAN)
    });
    assert!(close(h.std_dev, mc, 0.03), "hollow {} {mc}", h.std_dev);
    let e = torsion_ellipse_u(m(12.0, 0.1)?, m(7.0, 0.1)?)?;
    let mc = monte_carlo([12.0, 7.0], [0.1, 0.1], 0.0, |a, b| {
        torsion_ellipse(a, b).unwrap_or(f64::NAN)
    });
    assert!(close(e.std_dev, mc, 0.03), "ellipse {} {mc}", e.std_dev);
    let r = torsion_rectangle_u(m(12.0, 0.1)?, m(7.0, 0.1)?)?;
    let mc = monte_carlo([12.0, 7.0], [0.1, 0.1], 0.0, |a, b| {
        torsion_rectangle(a, b).unwrap_or(f64::NAN)
    });
    assert!(close(r.std_dev, mc, 0.03), "rectangle {} {mc}", r.std_dev);
    Ok(())
}

#[test]
fn rectangle_corner_is_not_below_0_99_of_monte_carlo() -> R {
    // The nominal point is within 2 std_dev of width = height; one input uncertain, both, linked.
    let cases = [
        ([5.0, 5.02], [0.05, 0.05], 0.0),
        ([5.0, 5.0], [0.05, 0.05], 0.0),
        ([5.0, 5.0], [0.0, 0.1], 0.0),
        ([5.03, 5.0], [0.05, 0.05], 0.9),
        ([5.0, 5.0], [0.05, 0.05], -0.9),
        ([5.0, 5.0], [0.05, 0.05], 1.0),
    ];
    for (x, s, rho) in cases {
        let corr = [[1.0, rho], [rho, 1.0]];
        let r = torsion_rectangle_propagate(x, s, Some(&corr))?;
        // rho = 1 with equal inputs: width - height is always 0, so no seam is crossed.
        let want = if rho < 1.0 {
            Some(WarningKind::NearLimit)
        } else {
            None
        };
        assert_eq!(r.output.warning.map(|w| w.kind), want, "{x:?}");
        let mc = monte_carlo(x, s, rho, |a, b| {
            torsion_rectangle(a, b).unwrap_or(f64::NAN)
        });
        assert!(
            r.output.std_dev >= 0.99 * mc,
            "{x:?} {s:?} {rho}: {} < {mc}",
            r.output.std_dev
        );
        // the std_dev and the gradient agree
        let sd = ((r.gradient[0] * s[0]).powi(2)
            + (r.gradient[1] * s[1]).powi(2)
            + 2.0 * rho * r.gradient[0] * r.gradient[1] * s[0] * s[1])
            .sqrt();
        assert!(
            close(sd, r.output.std_dev, 1e-9),
            "{sd} {}",
            r.output.std_dev
        );
    }
    // away from the corner: no warning
    assert!(
        torsion_rectangle_u(m(8.0, 0.05)?, m(5.0, 0.05)?)?
            .warning
            .is_none()
    );
    // exact inputs at the seam: std_dev 0, plain value
    let r = torsion_rectangle_u(m(5.0, 0.0)?, m(5.0, 0.0)?)?;
    assert_eq!(r.std_dev, 0.0);
    Ok(())
}

#[test]
fn gradient_of_exact_inputs_is_full() -> R {
    let p = shift_propagate([5.0_f64, 2.0, 0.5, 3.0, 1.0, 2.0], [0.0; 6], None)?;
    assert_eq!(p.gradient[0], [1.0, 0.0, 0.0, 4.0, 0.0, 12.0]);
    assert_eq!(p.gradient[1], [0.0, 1.0, 0.0, 1.0, 6.0, 0.0]);
    assert_eq!(p.gradient[2], [0.0, 0.0, 1.0, 2.0, 6.0, 3.0]);
    let p = torsion_rectangle_propagate([6.0_f64, 4.0], [0.0; 2], None)?;
    assert!(p.gradient.iter().all(|g| *g > 0.0 && g.is_finite()));
    Ok(())
}

#[test]
fn f32_forms_round_once() -> R {
    let a = torsion_ellipse_u(Measured::new(6.0_f32, 0.1)?, Measured::new(4.0_f32, 0.1)?)?;
    let b = torsion_ellipse_u(m(6.0, 0.1)?, m(4.0, 0.1)?)?;
    assert!((f64::from(a.std_dev) - b.std_dev).abs() <= f64::from(f32::EPSILON) * b.std_dev);
    Ok(())
}
