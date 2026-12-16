"""One-off: replace the shear-area internals of src/fem.rs."""

from pathlib import Path

path = Path(__file__).resolve().parents[2] / "src/fem.rs"
text = path.read_text()
start = text.index("#[derive(Clone, Copy)]\nenum ShearMethod")
end = text.index("/// Calls `f(x, y, weight)`")
text = text[:start] + text[end:]

start = text.index("/// The inputs of one force direction.")
end = text.index("/// Shear areas of a triangulated section by the strain-energy")
new = """/// The shear area (normalized) of the force along `unit`, for the axial stress rate `a x + b y`.
/// `work` holds the stress functions for `nu = 0` and for the Poisson part, then 4 values for each
/// node. `mu` is `nu / (1 + nu)`; `cowper` selects the definition.
fn shear_area<T: Float>(
    mesh: &Mesh<'_, T>,
    torsion: &[T],
    work: &mut [T],
    [a, b, mu]: [T; 3],
    [ux, uy]: [T; 2],
    cowper: bool,
) -> Result<T, Error> {
    let (f0, rest) = work.split_at_mut(torsion.len());
    let (f1, rest) = rest.split_at_mut(torsion.len());
    solve(mesh, f0, rest, true, |e| {
        let f = combine(a, e.x, b, e.y);
        f.map(|v| e.area / T::from_f64(12.0) * (v + sum(f)))
    })?;
    solve(mesh, f1, rest, true, |e| {
        let (mut hx, mut hy) = (T::ZERO, T::ZERO);
        quadrature(e, |x, y, weight| {
            let [px, py] = particular(a, b, x, y);
            hx += weight * px;
            hy += weight * py;
        });
        combine(hx, e.b, hy, e.c).map(|v| -v / e.det)
    })?;
    let area = mesh.elements().fold(T::ZERO, |s, e| s + e.area);
    // At each point: the weight, the position, grad f0, the shear stress before the torsion part
    // and grad w of the torsion function.
    let visit = |f: &mut dyn FnMut(T, [T; 2], [T; 2], [T; 2], [T; 2])| {
        for e in mesh.elements() {
            let ((g0x, g0y), (g1x, g1y)) = (e.gradient(f0), e.gradient(f1));
            let (wx, wy) = e.gradient(torsion);
            quadrature(&e, |x, y, weight| {
                let [hx, hy] = particular(a, b, x, y);
                let stress = [g0x + mu * (g1x + hx), g0y + mu * (g1y + hy)];
                f(weight, [x, y], [g0x, g0y], stress, [wx, wy]);
            });
        }
    };
    // The torsion part of the stress: c times (grad w + (-y, x)).
    let (mut cross, mut polar) = (T::ZERO, T::ZERO);
    visit(&mut |weight, [x, y], _, [sx, sy], [wx, wy]| {
        let (tx, ty) = (wx - y, wy + x);
        cross += weight * (sx * tx + sy * ty);
        polar += weight * (tx * tx + ty * ty);
    });
    let c = cross / polar;
    let mut total = if cowper { T::ONE / area } else { T::ZERO };
    visit(&mut |weight, [x, y], [g0x, g0y], [sx, sy], [wx, wy]| {
        total += weight
            * if cowper {
                // Shear modulus times the gradient of the axial warping.
                let (half, squares) = (mu * T::HALF, (x * x - y * y) * T::HALF);
                let gx = sx + half * (a * squares + b * x * y) - c * wx;
                let gy = sy + half * (a * x * y - b * squares) - c * wy;
                (g0x - ux / area) * gx + (g0y - uy / area) * gy
            } else {
                let (rx, ry) = (sx - c * (wx - y), sy - c * (wy + x));
                rx * rx + ry * ry
            };
    });
    if total > T::ZERO && total.is_finite() {
        Ok(T::ONE / total)
    } else {
        Err(Error::OutOfRange { name: "shear_area" })
    }
}

fn shear_areas<T: Float>(
    nodes: &[[T; 2]],
    triangles: &[[usize; 3]],
    poisson_ratio: T,
    work: &mut [T],
    cowper: bool,
) -> Result<ShearAreas<T>, Error> {
    // A NaN fails the first comparison.
    if !(poisson_ratio > -T::ONE && poisson_ratio <= T::HALF) {
        return Err(invalid("poisson_ratio", "must be above -1 and at most 0.5"));
    }
    let mesh = check_mesh(nodes, triangles)?;
    let Some(work) = work.get_mut(..shear_work_len(nodes.len())) else {
        return Err(invalid("work", "shorter than shear_work_len(nodes)"));
    };
    let (torsion, work) = work.split_at_mut(nodes.len());
    check_connected(triangles, torsion)?;
    solve(&mesh, torsion, work, false, torsion_load)?;
    let zero = T::ZERO;
    let (mut area, mut ixx, mut iyy, mut ixy) = (zero, zero, zero, zero);
    for e in mesh.elements() {
        area += e.area;
        ixx += e.product(e.y, e.y);
        iyy += e.product(e.x, e.x);
        ixy += e.product(e.x, e.y);
    }
    let det = ixx * iyy - ixy * ixy;
    if det <= T::EPSILON * ixx * iyy {
        return Err(Error::ZeroArea);
    }
    let mu = poisson_ratio / (T::ONE + poisson_ratio);
    let mut one = |a: T, b: T, unit| shear_area(&mesh, torsion, work, [a, b, mu], unit, cowper);
    let along_y = one(ixx / det, -ixy / det, [T::ONE, zero])?;
    let along_z = one(-ixy / det, iyy / det, [zero, T::ONE])?;
    Ok(ShearAreas {
        asy: rescale(along_y, mesh.scale, 2, "shear_area")?,
        asz: rescale(along_z, mesh.scale, 2, "shear_area")?,
        ky: along_y / area,
        kz: along_z / area,
    })
}

"""
text = text[:start] + new + text[end:]
text = text.replace("work, ShearMethod::Energy)", "work, false)")
text = text.replace("work, ShearMethod::Cowper)", "work, true)")
path.write_text(text)

path = path.parents[1] / "tests/fem.rs"
text = path.read_text()
start = text.index("/// Both ends of the range of Poisson's ratio")
end = text.index("#[test]\nfn shear_areas_move_and_scale")
new = """/// Both ends of the range of Poisson's ratio and two values inside it.
const RATIOS: [f64; 4] = [-0.5, 0.0, 0.3, 0.5];

fn rectangle(a: f64, b: f64) -> Mesh {
    let side = |length| lines(&[0.0, length], &[14]);
    grid(&side(a), &side(b), |_, _| true)
}

/// Both coefficients of `mesh` are within 1 per cent of `expected(nu)`.
fn coefficients(mesh: &Mesh, f: ShearFn, ratios: &[f64], expected: impl Fn(f64) -> f64) {
    for &nu in ratios {
        let s = mesh.shear(f, nu);
        near(s.ky, expected(nu), 0.01, "ky");
        near(s.kz, expected(nu), 0.01, "kz");
    }
}

#[test]
fn cowper_rectangle() {
    for mesh in [rectangle(1.0, 1.0), rectangle(1.0, 2.0)] {
        coefficients(&mesh, shear_areas_cowper, &RATIOS, |nu| {
            10.0 * (1.0 + nu) / (12.0 + 11.0 * nu)
        });
    }
}

#[test]
fn cowper_circle() {
    let circle = ellipse(1.0, 1.0, 0.0, 8, 44);
    coefficients(&circle, shear_areas_cowper, &RATIOS, |nu| {
        6.0 * (1.0 + nu) / (7.0 + 6.0 * nu)
    });
}

#[test]
fn pilkey_rectangle_and_circle() {
    let tall = rectangle(1.0, 2.0);
    coefficients(&tall, shear_areas_pilkey, &[0.0], |_| 5.0 / 6.0);
    let s = tall.shear(shear_areas_pilkey, 0.0);
    near(s.asy, 2.0 * s.ky, 1e-9, "rectangle area");
    let circle = ellipse(1.0, 1.0, 0.0, 8, 44);
    coefficients(&circle, shear_areas_pilkey, &RATIOS, |nu| {
        6.0 * (1.0 + nu).powi(2) / (7.0 + 14.0 * nu + 8.0 * nu * nu)
    });
}

#[test]
fn cowper_thin_tube() {
    let tube = ellipse(1.0, 1.0, 0.98, 2, 80);
    coefficients(&tube, shear_areas_cowper, &[0.0, 0.3], |nu| {
        2.0 * (1.0 + nu) / (4.0 + 3.0 * nu)
    });
}

"""
text = text[:start] + new + text[end:]
path.write_text(text)
