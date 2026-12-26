//! Tests of `principal_u` and `principal_propagate`.
//!
//! Given / When / Then criteria:
//! - reference: Given `tests/data/uncertain_principal_reference.tsv`, When replayed, Then each
//!   gradient agrees with the mpmath value (relative 1e-9 of the largest entry).
//! - correlated: Given a correlation matrix, When `principal_propagate` runs, Then the `std_dev`
//!   is `sqrt(g C g^T)` with the reference gradient.
//! - bits: Given any point, When `principal_u` runs, Then the value bits are the plain bits.
//! - seam (theta jump): Given `ixx < iyy` and `ixy` within 2 `std_dev` of 0, When `principal_u`
//!   runs, Then `theta` is unavailable and `i1`, `i2` are available.
//! - seam (cone): Given `ixx = iyy` and `ixy = 0`, Then `theta` is unavailable and `i1`, `i2`
//!   have the warning `near_limit`.
use ricemath_sections::transform::{Moments, principal, principal_propagate, principal_u};
use ricemath_sections::uncertain::{Measured, UncertainError, WarningKind};

type R = Result<(), Box<dyn core::error::Error>>;

fn m(v: f64, s: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(v, s)?)
}

type RefRow = (String, Vec<f64>, Vec<f64>);

fn reference() -> Result<Vec<RefRow>, Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join("tests/data/uncertain_principal_reference.tsv"))?;
    let mut rows = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let num = |s: &str| -> Result<Vec<f64>, core::num::ParseFloatError> {
            s.split(',').map(str::parse).collect()
        };
        rows.push((f[1].to_string(), num(f[2])?, num(f[3])?));
    }
    Ok(rows)
}

fn index(out: &str) -> usize {
    ["i1", "i2", "theta"]
        .iter()
        .position(|n| *n == out)
        .unwrap_or(99)
}

#[test]
fn gradient_agrees_with_the_reference() -> R {
    let rows = reference()?;
    assert_eq!(rows.len(), 15);
    for (out, x, want) in rows {
        let g = principal_propagate([x[0], x[1], x[2]], [0.0; 3], None)?.gradient[index(&out)];
        let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (a, b) in g.iter().zip(&want) {
            assert!((a - b).abs() <= 1e-9 * scale, "{out} {x:?}: {a} vs {b}");
        }
    }
    Ok(())
}

#[test]
fn correlated_inputs_use_the_full_matrix() -> R {
    let sd = [0.1, 0.2, 0.05];
    let c = [[1.0, 0.6, -0.3], [0.6, 1.0, 0.4], [-0.3, 0.4, 1.0]];
    for (out, x, g) in reference()? {
        let p = principal_propagate([x[0], x[1], x[2]], sd, Some(&c))?;
        let mut var = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                var += g[i] * g[j] * sd[i] * sd[j] * c[i][j];
            }
        }
        let k = index(&out);
        let got = [p.output.i1, p.output.i2, p.output.theta][k]?.std_dev;
        assert!((got - var.sqrt()).abs() <= 1e-9 * var.sqrt(), "{out} {x:?}");
        // The independent result differs, so the matrix is used.
        let q = principal_propagate([x[0], x[1], x[2]], sd, None)?;
        let ind = [q.output.i1, q.output.i2, q.output.theta][k]?.std_dev;
        assert!((ind - got).abs() > 1e-6 * got, "{out} {x:?}");
    }
    Ok(())
}

#[test]
fn value_bits_are_the_plain_bits() -> R {
    for x in [
        [5.0, 2.0, 0.5],
        [1.2, 3.4, -0.7],
        [2.0, 2.0, 0.0],
        [1.0, 4.0, 0.0],
    ] {
        let p = principal(Moments {
            ixx: x[0],
            iyy: x[1],
            ixy: x[2],
        });
        let r = principal_u(m(x[0], 0.0)?, m(x[1], 0.0)?, m(x[2], 0.0)?)?;
        assert_eq!(r.i1?.value.to_bits(), p.i1.to_bits());
        assert_eq!(r.i2?.value.to_bits(), p.i2.to_bits());
        if let Ok(t) = r.theta {
            assert_eq!(t.value.to_bits(), p.theta.to_bits());
            assert_eq!(t.std_dev, 0.0);
        }
    }
    Ok(())
}

#[test]
fn theta_jump_is_unavailable() -> R {
    // ixx < iyy and ixy within 2 std_dev of 0: the stored angle may be +pi/2 or -pi/2 + small.
    let r = principal_u(m(1.0, 0.01)?, m(4.0, 0.01)?, m(0.005, 0.01)?)?;
    assert!(r.theta.is_err());
    assert!(r.i1?.std_dev > 0.0 && r.i2?.std_dev > 0.0);
    // Far from the jump, or with ixx > iyy, theta is available.
    assert!(
        principal_u(m(1.0, 0.01)?, m(4.0, 0.01)?, m(0.5, 0.01)?)?
            .theta
            .is_ok()
    );
    assert!(
        principal_u(m(4.0, 0.01)?, m(1.0, 0.01)?, m(0.005, 0.01)?)?
            .theta
            .is_ok()
    );
    // An exact ixy = 0 is a point of the stored range: no jump to report.
    assert!(
        principal_u(m(1.0, 0.01)?, m(4.0, 0.01)?, m(0.0, 0.0)?)?
            .theta
            .is_ok()
    );
    // Gradient of an unavailable output is NaN.
    let p = principal_propagate([1.0_f64, 4.0, 0.005], [0.01; 3], None)?;
    assert!(p.gradient[2].iter().all(|g| g.is_nan()));
    Ok(())
}

#[test]
fn cone_has_the_warning_and_theta_is_unavailable() -> R {
    let r = principal_u(m(2.0, 0.01)?, m(2.0, 0.01)?, m(0.0, 0.01)?)?;
    assert!(r.theta.is_err());
    for f in [r.i1?, r.i2?] {
        let w = f.warning.ok_or("warning")?;
        assert!(matches!(w.kind, WarningKind::NearLimit));
        assert_eq!(w.input, "ixx");
        assert!(f.std_dev.is_finite() && f.std_dev > 0.0);
    }
    // Away from the cone there is no warning.
    assert!(
        principal_u(m(5.0, 0.01)?, m(2.0, 0.01)?, m(0.5, 0.01)?)?
            .i1?
            .warning
            .is_none()
    );
    Ok(())
}

#[test]
fn bad_inputs_are_refused_and_f32_runs() -> R {
    assert!(matches!(
        principal_propagate([1.0, 2.0, 3.0], [-1.0, 0.0, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(principal_propagate([1.0, 2.0, 3.0], [0.1; 3], Some(&bad)).is_err());
    let r = principal_u(
        Measured::new(5.0_f32, 0.1)?,
        Measured::new(2.0, 0.1)?,
        Measured::new(0.5, 0.05)?,
    )?;
    assert!(r.i1?.std_dev > 0.0 && r.theta?.std_dev > 0.0);
    Ok(())
}
