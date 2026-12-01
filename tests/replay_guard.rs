//! The replay helpers reject wrong results: each test gives them a broken function and expects
//! the panic with the list of failed rows. Two tests show that the torsion helper accepts a
//! correct value that the seed can compute: the polar second moment of a circle.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::{Circle, Error, Float, HollowCircle, Rectangle, Section, Shape};

fn rectangle<T: Float>(p: &[T]) -> Result<Section<T>, Error> {
    Rectangle::new(p[0], p[1])?.section()
}

fn unit_square<T: Float>() -> Result<Section<T>, Error> {
    Rectangle::new(T::ONE, T::ONE)?.section()
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_a_small_factor_fails() {
    common::replay_sections::<f64, _>("rectangle", |p| {
        let mut s = rectangle(p)?;
        s.ixx *= 1.0 + 1e-12;
        Ok(s)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_in_f32_fails() {
    common::replay_sections::<f32, _>("circle", |p| {
        let mut s = Circle::new(p[0])?.section()?;
        s.area *= 1.0 + 1e-4;
        Ok(s)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_input_check_or_range_rule_fails() {
    // A value for every row: the error rows (InvalidInput and OutOfRange) fail.
    common::replay_sections::<f64, _>("rectangle", |p| rectangle(p).or_else(|_| unit_square()));
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_plastic_modulus_fails() {
    common::replay_sections::<f64, _>("rectangle", |p| {
        let mut s = rectangle(p)?;
        s.zpx = None;
        Ok(s)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_principal_angle_fails() {
    common::replay_sections::<f64, _>("rectangle", |p| {
        let mut s = rectangle(p)?;
        s.theta += 0.25;
        Ok(s)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn the_difference_of_two_circles_fails_the_thin_wall_rows() {
    // The naive form of a pipe: outer circle minus inner circle (a difference of fourth powers).
    common::replay_sections::<f64, _>("hollow_circle", |p| {
        let mut s = HollowCircle::new(p[0], p[1])?.section()?;
        let outer = Circle::new(p[0])?.section()?;
        let inner = Circle::new(p[0] - 2.0 * p[1])?.section()?;
        s.ixx = outer.ixx - inner.ixx;
        s.iyy = outer.iyy - inner.iyy;
        Ok(s)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_function_fails_the_polygon_rows() {
    // The helper reads rows with any number of vertices; the unit square is not their result.
    common::replay_sections::<f64, _>("polygon", |p| {
        if p.len() < 6 {
            return Err(Error::TooFewVertices { count: p.len() / 2 });
        }
        unit_square()
    });
}

#[test]
fn the_torsion_helper_accepts_the_polar_moment_of_a_circle() {
    // The torsion constant of a circle is its polar second moment, and the seed has `Circle`.
    let r = common::replay_torsion::<f64, _>("torsion_circle", |p| {
        Circle::new(p[0])?.section().map(|s| s.polar)
    });
    assert_eq!((r.rows, r.error_rows), (15, 6));
    let r = common::replay_torsion::<f32, _>("torsion_circle", |p| {
        Circle::new(p[0])?.section().map(|s| s.polar)
    });
    assert_eq!((r.rows, r.error_rows), (15, 8));
}

#[test]
fn the_torsion_helper_accepts_the_polar_moment_of_a_pipe() {
    let r = common::replay_torsion::<f64, _>("torsion_hollow_circle", |p| {
        HollowCircle::new(p[0], p[1])?.section().map(|s| s.polar)
    });
    assert_eq!((r.rows, r.error_rows), (20, 11));
    let r = common::replay_torsion::<f32, _>("torsion_hollow_circle", |p| {
        HollowCircle::new(p[0], p[1])?.section().map(|s| s.polar)
    });
    assert_eq!((r.rows, r.error_rows), (20, 13));
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_torsion_constant_fails() {
    common::replay_torsion::<f64, _>("torsion_circle", |p| {
        Circle::new(p[0])?.section().map(|s| s.ixx)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_plastic_result_fails() {
    common::replay_plastic::<f64, _>("polygon_plastic", |p| {
        if p.len() < 6 {
            return Err(Error::TooFewVertices { count: p.len() / 2 });
        }
        Ok([1.0; 4])
    });
}

#[test]
fn pairs_makes_vertices() {
    assert_eq!(
        common::pairs(&[0.0_f64, 1.0, 2.0, 3.0]),
        [[0.0, 1.0], [2.0, 3.0]]
    );
}
