//! Numeric checks of the derivations written in `docs/methods/`: each value is calculated here from the
//! printed formula, with its own arithmetic, and compared with the crate.
use ricemath_sections::channel_tee::Channel;
use ricemath_sections::i_shape::IShape;
use ricemath_sections::polygon;
use ricemath_sections::torsion::{torsion_equilateral_triangle, torsion_rectangle};

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} vs {b}");
}

#[test]
fn polygon_edge_sums() {
    // L shape, counter-clockwise; the edge sums of the method file about the origin.
    let p = [
        [0.0, 0.0],
        [4.0, 0.0],
        [4.0, 1.0],
        [1.0, 1.0],
        [1.0, 3.0],
        [0.0, 3.0],
    ];
    let (mut a, mut sx, mut sy, mut ix) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..p.len() {
        let (x0, y0) = (p[i][0], p[i][1]);
        let (x1, y1) = (p[(i + 1) % p.len()][0], p[(i + 1) % p.len()][1]);
        let c = x0 * y1 - x1 * y0;
        a += c / 2.0;
        sx += c * (y0 + y1) / 6.0;
        sy += c * (x0 + x1) / 6.0;
        ix += c * (y0 * y0 + y0 * y1 + y1 * y1) / 12.0;
    }
    let (yc, xc) = (sx / a, sy / a);
    let s = polygon(&p).unwrap();
    close(s.area, a, 1e-13);
    close(s.cx, xc, 1e-13);
    close(s.cy, yc, 1e-13);
    close(s.ixx, ix - a * yc * yc, 1e-12);
}

#[test]
fn equilateral_triangle_stress_function_and_j() {
    // f = (2/h) d1 d2 d3 has laplacian -2 (central differences), and J = sqrt(3) side^4/80.
    let side = 3.0_f64;
    let h = 3.0_f64.sqrt() * side / 2.0;
    let r3 = 3.0_f64.sqrt();
    let f = |x: f64, y: f64| 2.0 / h * y * ((r3 * x - y) / 2.0) * ((r3 * (side - x) - y) / 2.0);
    let (x, y, e) = (side / 2.0, h / 3.0, 1e-3);
    let lap = (f(x + e, y) + f(x - e, y) + f(x, y + e) + f(x, y - e) - 4.0 * f(x, y)) / (e * e);
    assert!((lap + 2.0).abs() < 1e-5, "{lap}");
    close(
        torsion_equilateral_triangle(side).unwrap(),
        r3 * side.powi(4) / 80.0,
        1e-13,
    );
}

#[test]
fn rectangle_torsion_series() {
    let (big, small) = (2.0_f64, 1.0_f64);
    let pi = core::f64::consts::PI;
    let mut sum = 0.0;
    for n in (1..4001).step_by(2) {
        let n = f64::from(n);
        sum += (n * pi * big / (2.0 * small)).tanh() / n.powi(5);
    }
    let j = big * small.powi(3) * (1.0 / 3.0 - 64.0 / pi.powi(5) * (small / big) * sum);
    close(torsion_rectangle(big, small).unwrap(), j, 1e-12);
}

#[test]
fn channel_and_i_shape_thin_wall_forms() {
    let (d, bf, tf, tw) = (10.0_f64, 4.0, 0.5, 0.3);
    let c = Channel::new(d, bf, tf, tw).unwrap();
    let (b, h) = (bf - tw / 2.0, d - tf);
    let i = h * h * (6.0 * b * tf + h * tw) / 12.0;
    let e = b * b * h * h * tf / (4.0 * i);
    close(c.shear_centre_x(), tw / 2.0 - e, 1e-12);
    // Cw = integral W^2 t ds with W = e y in the web, running from e h/2 to -(h/2)(b - e) along a flange.
    let web = tw * h * (e * h / 2.0).powi(2) / 3.0;
    let (ja, tip) = (e * h / 2.0, -(h / 2.0) * (b - e));
    let flange = 2.0 * tf * b * (ja * ja + ja * tip + tip * tip) / 3.0;
    close(c.warping_constant(), web + flange, 1e-12);
    let s = IShape::new(10.0_f64, 3.0, 0.4, 5.0, 0.6, 0.3).unwrap();
    let hh = 10.0 - 0.2 - 0.3;
    let (i1, i2) = (0.4 * 27.0 / 12.0, 0.6 * 125.0 / 12.0);
    close(s.warping_constant(), hh * hh * i1 * i2 / (i1 + i2), 1e-12);
    close(s.shear_centre_y(), 0.3 + hh * i1 / (i1 + i2), 1e-12);
}
