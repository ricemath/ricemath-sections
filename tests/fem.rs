//! Finite-element torsion, shear centre and warping constant against closed forms.
//!
//! The reference values are the mpmath rows of `tests/fixtures/torsion.tsv` and the thin-wall rows of
//! `tests/data/{i,channel}_warping.tsv`. A mesh has a discretisation error far above the rounding
//! tolerance of those files, so each check here states its own relative tolerance.
use ricemath_sections::Error;
use ricemath_sections::fem::*;

struct Mesh {
    nodes: Vec<[f64; 2]>,
    triangles: Vec<[usize; 3]>,
}

impl Mesh {
    fn j(&self) -> f64 {
        let mut work = vec![0.0; fem_work_len(self.nodes.len())];
        torsion_constant_fem(&self.nodes, &self.triangles, &mut work).unwrap()
    }
    fn centre(&self) -> [f64; 2] {
        let mut work = vec![0.0; fem_work_len(self.nodes.len())];
        shear_centre_trefftz(&self.nodes, &self.triangles, &mut work).unwrap()
    }
    fn cw(&self) -> f64 {
        let mut work = vec![0.0; fem_work_len(self.nodes.len())];
        warping_constant_fem(&self.nodes, &self.triangles, &mut work).unwrap()
    }
}

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).expect("small count"))
}

/// The smallest count of cells, at most 1000, that is not below `x`.
fn cells(x: f64) -> usize {
    (1..1000).find(|&n| real(n) >= x - 1e-9).unwrap_or(1000)
}

fn single(x: f64) -> f32 {
    x.to_string().parse().expect("number")
}

/// Grid lines: each interval between two breaks is cut into its number of parts.
fn lines(breaks: &[f64], parts: &[usize]) -> Vec<f64> {
    let mut out = vec![breaks[0]];
    for (w, &n) in breaks.windows(2).zip(parts) {
        for i in 1..=n {
            out.push(w[0] + (w[1] - w[0]) * real(i) / real(n));
        }
    }
    out
}

/// The cells of a grid whose centre is inside the outline, two triangles each.
fn grid(xs: &[f64], ys: &[f64], inside: impl Fn(f64, f64) -> bool) -> Mesh {
    let mut ids = vec![usize::MAX; xs.len() * ys.len()];
    let mut mesh = Mesh {
        nodes: vec![],
        triangles: vec![],
    };
    for i in 0..xs.len() - 1 {
        for j in 0..ys.len() - 1 {
            if !inside(
                f64::midpoint(xs[i], xs[i + 1]),
                f64::midpoint(ys[j], ys[j + 1]),
            ) {
                continue;
            }
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(a, b)| {
                let slot = &mut ids[a * ys.len() + b];
                if *slot == usize::MAX {
                    *slot = mesh.nodes.len();
                    mesh.nodes.push([xs[a], ys[b]]);
                }
                *slot
            });
            mesh.triangles.push([c[0], c[1], c[2]]);
            mesh.triangles.push([c[0], c[2], c[3]]);
        }
    }
    mesh
}

/// An ellipse, or with `inner > 0` an elliptic tube, in rings of `around` segments.
fn ellipse(a: f64, b: f64, inner: f64, rings: usize, around: usize) -> Mesh {
    let mut mesh = Mesh {
        nodes: vec![],
        triangles: vec![],
    };
    let first = usize::from(inner <= 0.0);
    if first == 1 {
        mesh.nodes.push([0.0, 0.0]);
    }
    for r in first..=rings {
        let f = inner + (1.0 - inner) * real(r) / real(rings);
        for k in 0..around {
            let t = core::f64::consts::TAU * real(k) / real(around);
            mesh.nodes.push([f * a * t.cos(), f * b * t.sin()]);
        }
    }
    let at = |r: usize, k: usize| first + (r - first) * around + k % around;
    for k in 0..around {
        if first == 1 {
            mesh.triangles.push([0, at(1, k), at(1, k + 1)]);
        }
        for r in first..rings {
            mesh.triangles
                .push([at(r, k), at(r + 1, k), at(r + 1, k + 1)]);
            mesh.triangles
                .push([at(r, k), at(r + 1, k + 1), at(r, k + 1)]);
        }
    }
    mesh
}

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs(),
        "{what}: {actual} versus {expected}"
    );
}

/// The f64 value rows of one item of the torsion fixture: parameters and J.
fn fixture(item: &str) -> Vec<(Vec<f64>, f64)> {
    include_str!("fixtures/torsion.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == item && f[4] == "-")
        .map(|f| {
            let params = f[2].split(',').map(|v| v.parse().unwrap()).collect();
            (params, f[5].parse().unwrap())
        })
        .collect()
}

/// Sizes whose aspect ratio a small mesh resolves.
fn moderate(p: &[f64]) -> bool {
    let (a, b) = (p[0], p[p.len() - 1]);
    a.max(b) <= 4.0 * a.min(b)
}

#[test]
fn rectangle_j_matches_fixture() {
    let rows: Vec<_> = fixture("torsion_rectangle")
        .into_iter()
        .filter(|r| moderate(&r.0))
        .collect();
    assert!(rows.len() >= 3, "{}", rows.len());
    for (p, j) in rows.into_iter().take(4) {
        let short = p[0].min(p[1]);
        let n = [p[0], p[1]].map(|side| cells(16.0 * side / short));
        let mesh = grid(
            &lines(&[0.0, p[0]], &n[..1]),
            &lines(&[0.0, p[1]], &n[1..]),
            |_, _| true,
        );
        near(mesh.j(), j, 0.01, "rectangle J");
    }
}

#[test]
fn circle_j_matches_fixture() {
    let rows = fixture("torsion_circle");
    assert!(rows.len() >= 3);
    for (p, j) in rows.into_iter().take(4) {
        let mesh = ellipse(p[0] / 2.0, p[0] / 2.0, 0.0, 12, 64);
        near(mesh.j(), j, 0.01, "circle J");
    }
}

#[test]
fn ellipse_j_matches_fixture() {
    let rows: Vec<_> = fixture("torsion_ellipse")
        .into_iter()
        .filter(|r| moderate(&r.0))
        .collect();
    assert!(rows.len() >= 3);
    for (p, j) in rows.into_iter().take(4) {
        // The parameters are the full axes.
        let mesh = ellipse(p[0] / 2.0, p[1] / 2.0, 0.0, 10, 56);
        near(mesh.j(), j, 0.02, "ellipse J");
    }
}

#[test]
fn hole_tube_j_and_centre() {
    // A round tube does not warp: J is the polar second moment.
    let tube = ellipse(1.0, 1.0, 0.6, 6, 96);
    let exact = core::f64::consts::PI / 2.0 * (1.0 - 0.6_f64.powi(4));
    near(tube.j(), exact, 0.005, "tube J");
    let [x, y] = tube.centre();
    assert!(x.abs() < 1e-9 && y.abs() < 1e-9, "{x} {y}");
    assert!(tube.cw() < 1e-12);
}

#[test]
fn square_with_a_square_hole_is_stiffer_when_solid() {
    let cut = lines(&[0.0, 0.25, 0.75, 1.0], &[8, 16, 8]);
    let solid = grid(&cut, &cut, |_, _| true);
    let holed = grid(&cut, &cut, |x, y| {
        !(x > 0.25 && x < 0.75 && y > 0.25 && y < 0.75)
    });
    assert!(holed.j() > 0.0 && holed.j() < solid.j());
    let [x, y] = holed.centre();
    assert!((x - 0.5).abs() < 1e-8 && (y - 0.5).abs() < 1e-8, "{x} {y}");
}

/// Rows of a warping data file of the kind f64, by name.
fn data(text: &str, name: &str) -> Vec<f64> {
    text.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|f| f.len() > 2 && f[0] == "f64" && f[1] == name)
        .expect("row")[2..]
        .iter()
        .map(|v| v.parse().unwrap())
        .collect()
}

/// An I section with the web on the y axis and the bottom edge at y = 0.
fn i_mesh(v: &[f64]) -> Mesh {
    let (d, bt, tt, bb, tb, tw) = (v[0], v[1], v[2], v[3], v[4], v[5]);
    let (small, large) = (bt.min(bb) / 2.0, bt.max(bb) / 2.0);
    let mut x = vec![-large, -small, -tw / 2.0, tw / 2.0, small, large];
    x.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let parts: Vec<usize> = x
        .windows(2)
        .map(|w| {
            if w[1] - w[0] <= tw * 1.5 {
                2
            } else {
                cells(36.0 * (w[1] - w[0]) / large)
            }
        })
        .collect();
    let y = lines(&[0.0, tb, d - tt, d], &[2, 70, 2]);
    grid(&lines(&x, &parts), &y, |x, y| {
        x.abs() < tw / 2.0 || (y < tb && x.abs() < bb / 2.0) || (y > d - tt && x.abs() < bt / 2.0)
    })
}

fn check_i(v: &[f64], cw: f64, y: f64) {
    let mesh = i_mesh(v);
    near(mesh.cw(), cw, 0.03, "I Cw");
    let centre = mesh.centre();
    assert!(centre[0].abs() < 1e-4 * v[0], "{centre:?}");
    assert!(
        (centre[1] - y).abs() < 0.01 * v[0],
        "I shear centre {centre:?} {y}"
    );
}

#[test]
fn i_section_matches_thin_wall_reference() {
    let text = include_str!("data/i_warping.tsv");
    // Row 3: doubly symmetric with very thin walls.
    let v = data(text, "3");
    check_i(&v, v[7], v[6]);
    // Monosymmetric: the closed form that the rows of the data file verify.
    let v = [10.0, 4.0, 0.1, 8.0, 0.1, 0.05];
    let shape =
        ricemath_sections::i_shape::IShape::new(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap();
    check_i(&v, shape.warping_constant(), shape.shear_centre_y());
}

#[test]
fn wide_flange_keeps_the_thickness_warping() {
    // Row 5: the thin-wall value leaves out b^3 t^3 / 144 of each flange, which is large here.
    let v = data(include_str!("data/i_warping.tsv"), "5");
    let thickness = (v[1] * v[2]).powi(3) / 144.0 + (v[3] * v[4]).powi(3) / 144.0;
    near(
        i_mesh(&v).cw(),
        v[7] + thickness,
        0.03,
        "I Cw with thickness",
    );
}

#[test]
fn channel_matches_thin_wall_reference() {
    let v = data(include_str!("data/channel_warping.tsv"), "thin");
    let (d, bf, tf, tw) = (v[0], v[1], v[2] * 4.0, v[3] * 4.0);
    // The same formulas as the data row, at four times its wall thickness to limit the mesh.
    let shape = ricemath_sections::channel_tee::Channel::new(d, bf, tf, tw).unwrap();
    let mesh = grid(
        &lines(&[0.0, tw, bf], &[2, 48]),
        &lines(&[0.0, tf, d - tf, d], &[2, 96, 2]),
        |x, y| x < tw || y < tf || y > d - tf,
    );
    near(mesh.cw(), shape.warping_constant(), 0.03, "channel Cw");
    let [x, y] = mesh.centre();
    near(x, shape.shear_centre_x(), 0.03, "channel shear centre x");
    near(y, d / 2.0, 1e-4, "channel shear centre y");
}

#[test]
fn moving_and_scaling_the_mesh() {
    let base = grid(
        &lines(&[0.0, 0.2, 1.0], &[2, 8]),
        &lines(&[0.0, 0.2, 2.0], &[2, 16]),
        |x, y| x < 0.2 || y < 0.2,
    );
    let mut moved = Mesh {
        nodes: base
            .nodes
            .iter()
            .map(|p| [2.0 * p[0] + 50.0, 2.0 * p[1] - 7.0])
            .collect(),
        triangles: base.triangles.clone(),
    };
    // The other orientation gives the same result.
    moved.triangles.iter_mut().for_each(|t| t.swap(0, 1));
    near(moved.j(), 16.0 * base.j(), 1e-9, "J scale");
    near(moved.cw(), 64.0 * base.cw(), 1e-9, "Cw scale");
    let (a, b) = (base.centre(), moved.centre());
    near(b[0], 2.0 * a[0] + 50.0, 1e-9, "x");
    near(b[1], 2.0 * a[1] - 7.0, 1e-9, "y");
}

#[test]
fn single_precision_agrees() {
    let cut = lines(&[0.0, 1.0], &[10]);
    let mesh = grid(&cut, &cut, |_, _| true);
    let nodes: Vec<[f32; 2]> = mesh
        .nodes
        .iter()
        .map(|p| [single(p[0]), single(p[1])])
        .collect();
    let mut work = vec![0.0_f32; fem_work_len(nodes.len())];
    let j = torsion_constant_fem(&nodes, &mesh.triangles, &mut work).unwrap();
    near(f64::from(j), mesh.j(), 1e-4, "f32 J");
}

// Shear areas. The reference values are closed forms evaluated here, not typed numbers: Cowper
// (1966) for the rectangle, the solid circle and the thin circular tube; the energy (Pilkey)
// coefficient of the solid circle, 6 (1 + nu)^2 / (7 + 14 nu + 8 nu^2), and 5/6 for the rectangle
// at nu = 0. The sources were not read (see PROVENANCE.md). The relative tolerance is 1 per cent.

type ShearFn = fn(&[[f64; 2]], &[[usize; 3]], f64, &mut [f64]) -> Result<ShearAreas<f64>, Error>;

const METHODS: [ShearFn; 2] = [shear_areas_pilkey, shear_areas_cowper];

impl Mesh {
    fn shear(&self, f: ShearFn, nu: f64) -> ShearAreas<f64> {
        let mut work = vec![0.0; shear_work_len(self.nodes.len())];
        f(&self.nodes, &self.triangles, nu, &mut work).unwrap()
    }
}

/// Both ends of the range of Poisson's ratio and two values inside it.
const RATIOS: [f64; 4] = [-0.5, 0.0, 0.3, 0.5];

fn rectangle(a: f64, b: f64) -> Mesh {
    grid(
        &lines(&[0.0, a], &[14]),
        &lines(&[0.0, b], &[14]),
        |_, _| true,
    )
}

#[test]
fn cowper_rectangle() {
    let square = rectangle(1.0, 1.0);
    let tall = rectangle(1.0, 2.0);
    for nu in RATIOS {
        let expected = 10.0 * (1.0 + nu) / (12.0 + 11.0 * nu);
        for mesh in [&square, &tall] {
            let s = mesh.shear(shear_areas_cowper, nu);
            near(s.ky, expected, 0.01, "Cowper rectangle ky");
            near(s.kz, expected, 0.01, "Cowper rectangle kz");
        }
    }
}

#[test]
fn cowper_circle() {
    let circle = ellipse(1.0, 1.0, 0.0, 8, 44);
    for nu in RATIOS {
        let s = circle.shear(shear_areas_cowper, nu);
        let expected = 6.0 * (1.0 + nu) / (7.0 + 6.0 * nu);
        near(s.ky, expected, 0.01, "Cowper circle ky");
        near(s.kz, expected, 0.01, "Cowper circle kz");
    }
}

#[test]
fn pilkey_rectangle_and_circle() {
    let s = rectangle(1.0, 2.0).shear(shear_areas_pilkey, 0.0);
    near(s.ky, 5.0 / 6.0, 0.01, "rectangle ky");
    near(s.kz, 5.0 / 6.0, 0.01, "rectangle kz");
    near(s.asy, 2.0 * s.ky, 1e-9, "rectangle area");
    let circle = ellipse(1.0, 1.0, 0.0, 8, 44);
    for nu in RATIOS {
        let expected = 6.0 * (1.0 + nu).powi(2) / (7.0 + 14.0 * nu + 8.0 * nu * nu);
        let s = circle.shear(shear_areas_pilkey, nu);
        near(s.ky, expected, 0.01, "energy circle ky");
        near(s.kz, expected, 0.01, "energy circle kz");
    }
}

#[test]
fn cowper_thin_tube() {
    let tube = ellipse(1.0, 1.0, 0.98, 2, 80);
    for nu in [0.0, 0.3] {
        let expected = 2.0 * (1.0 + nu) / (4.0 + 3.0 * nu);
        near(
            tube.shear(shear_areas_cowper, nu).ky,
            expected,
            0.01,
            "Cowper tube",
        );
    }
}

#[test]
fn shear_areas_move_and_scale() {
    // An angle: not symmetric and not on principal axes.
    let base = grid(
        &lines(&[0.0, 0.2, 1.0], &[2, 8]),
        &lines(&[0.0, 0.2, 2.0], &[2, 16]),
        |x, y| x < 0.2 || y < 0.2,
    );
    let moved = Mesh {
        nodes: base
            .nodes
            .iter()
            .map(|p| [2.0 * p[0] + 50.0, 2.0 * p[1] - 7.0])
            .collect(),
        triangles: base.triangles.clone(),
    };
    for f in METHODS {
        let (a, b) = (base.shear(f, 0.3), moved.shear(f, 0.3));
        near(b.asy, 4.0 * a.asy, 1e-8, "asy");
        near(b.asz, 4.0 * a.asz, 1e-8, "asz");
        assert!(a.ky > 0.0 && a.ky < 1.0 && a.kz > a.ky, "{a:?}");
    }
}

#[test]
fn bad_shear_input_is_an_error() {
    // Just inside the open end of the range there is still a result.
    for f in METHODS {
        let s = rectangle(1.0, 1.0).shear(f, -0.999);
        assert!(s.asy.is_finite() && s.asy > 0.0, "{s:?}");
    }
    let mesh = rectangle(1.0, 1.0);
    let mut work = vec![0.0; shear_work_len(mesh.nodes.len())];
    for f in METHODS {
        for nu in [-1.0, -2.0, 0.500_001, f64::NAN, f64::INFINITY] {
            let out = f(&mesh.nodes, &mesh.triangles, nu, &mut work);
            assert!(
                matches!(
                    out,
                    Err(Error::InvalidInput {
                        name: "poisson_ratio",
                        ..
                    })
                ),
                "{nu}: {out:?}"
            );
        }
        let short = f(&mesh.nodes, &mesh.triangles, 0.3, &mut work[1..]);
        assert!(matches!(
            short,
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert!(f(&mesh.nodes, &[], 0.3, &mut work).is_err());
    }
}

/// All three functions give the same error.
fn refused(nodes: &[[f64; 2]], triangles: &[[usize; 3]], work: usize) -> Error {
    let mut work = vec![0.0; work];
    let error = torsion_constant_fem(nodes, triangles, &mut work).unwrap_err();
    assert_eq!(
        shear_centre_trefftz(nodes, triangles, &mut work).unwrap_err(),
        error
    );
    assert_eq!(
        warping_constant_fem(nodes, triangles, &mut work).unwrap_err(),
        error
    );
    error
}

#[test]
fn bad_meshes_are_errors() {
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [2.0, 0.0]];
    let two = [[0, 1, 2], [0, 2, 3]];
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } => name,
        other => panic!("{other}"),
    };
    // Collinear and repeated corners have zero area.
    assert_eq!(
        refused(&square, &[[0, 1, 2], [0, 1, 4]], 25),
        Error::ZeroArea
    );
    assert_eq!(
        refused(&square, &[[0, 1, 2], [0, 2, 2]], 25),
        Error::ZeroArea
    );
    assert_eq!(refused(&[[1.0, 1.0]; 4], &two, 25), Error::ZeroArea);
    assert_eq!(
        refused(&square[..2], &two, 25),
        Error::TooFewVertices { count: 2 }
    );
    assert_eq!(name(refused(&square[..4], &two[..1], 25)), "triangles");
    assert_eq!(name(refused(&square[..4], &[], 25)), "triangles");
    assert_eq!(
        name(refused(&square[..4], &[[0, 1, 2], [0, 2, 9]], 25)),
        "triangles"
    );
    assert_eq!(name(refused(&square, &two, 25)), "triangles");
    assert_eq!(name(refused(&square[..4], &two, 19)), "work");
    let nan = [[0.0, 0.0], [1.0, 0.0], [1.0, f64::NAN], [0.0, 1.0]];
    assert_eq!(name(refused(&nan, &two, 25)), "nodes");
    let huge = square.map(|p| [p[0] * 1e100, p[1] * 1e100]);
    let mut work = [0.0; 25];
    assert!(matches!(
        torsion_constant_fem(&huge[..4], &two, &mut work),
        Err(Error::OutOfRange { .. })
    ));
}
