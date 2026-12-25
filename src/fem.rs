//! Finite-element solver for the Saint-Venant warping function of a triangulated cross-section of any
//! shape: torsion constant, shear centre, warping constant and shear areas.
//!
//! # Method
//! The warping function `w` satisfies `laplacian(w) = 0` in the section and
//! `dw/dn = y nx - x ny` on every boundary (also the boundaries of holes). The elements are 3-node
//! triangles with a linear `w`. The linear system is solved by conjugate gradients with a diagonal
//! preconditioner, element by element, so no matrix is stored and nothing is allocated: the caller
//! gives a work slice of [`fem_work_len`] values. The torsion constant is the integral of
//! `(dw/dx - y)^2 + (dw/dy + x)^2`. The shear centre is the pole for which the warping function has
//! no first moment about either centroidal axis (Trefftz's definition; it does not depend on
//! Poisson's ratio). The warping constant is the integral of the square of the warping function about
//! that pole, with its mean removed.
//!
//! # Shear areas
//! `y` of `Asy` is the first coordinate of `nodes`, `z` of `Asz` the second. For a unit force
//! through the shear centre the stress is `grad f + nu / (1 + nu) h` less its torsion part:
//! `laplacian(f)` is minus the axial stress rate, `h` a quadratic compatibility field and `nu`
//! Poisson's ratio. [`shear_areas_pilkey`] takes the area from the strain energy,
//! [`shear_areas_cowper`] from Cowper's mean shear angle. They agree at `nu = 0` for a section
//! that is symmetric about an axis of the force.
//!
//! # Accuracy
//! The results are approximations. The error falls with the square of the element size on a smooth
//! or convex section; it falls more slowly at re-entrant corners. `J` is never below the exact value
//! of the meshed outline (up to rounding). Refine the mesh until the result no longer changes. Use
//! `f64` for thin-walled sections.
//!
//! # Mesh
//! `nodes` holds `[x, y]` pairs in any one length unit; `triangles` holds three node indices each,
//! in either orientation. Every node must be used, neighbouring triangles must share node indices
//! (a mesh in two separate pieces is refused), and triangles must not overlap (not checked). Pieces
//! that touch in one node only count as connected, but the model is not meaningful for them.
//!
//! # Citation
//! Pilkey, W. D. (2002), *Analysis and Design of Elastic Beams*, finite-element analysis of
//! Saint-Venant torsion (locator: missing; read: none). The code is written from the boundary-value
//! problem above.
//!
//! Cowper, G. R. (1966), The shear coefficient in Timoshenko's beam theory, *Journal of Applied
//! Mechanics* (locator: missing; read: none).

use crate::float::Float;
use crate::input::Error;

/// Number of values of work space for each node.
const PER_NODE: usize = 5;

/// Number of values the work slice must hold for a mesh of `nodes` nodes (saturating).
///
/// # Usage
/// Size the `work` argument of the functions of this module. The value is a count, without unit;
/// valid for every `nodes`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_sections::fem::fem_work_len(4), 20);
/// ```
///
/// # See also
/// [`torsion_constant_fem`]. Citation: none (an implementation detail of this crate).
///
/// # References
///
/// definition. Method: `docs/methods/fem.md#fem_work_len`.
#[must_use]
pub const fn fem_work_len(nodes: usize) -> usize {
    nodes.saturating_mul(PER_NODE)
}

/// Value `i`; the indices are checked once, in `check_mesh`.
fn at<T: Float>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or(T::ZERO)
}

fn add<T: Float>(v: &mut [T], i: usize, value: T) {
    if let Some(slot) = v.get_mut(i) {
        *slot += value;
    }
}

/// One triangle in normalized coordinates (origin at the centroid, unit size).
struct Element<T> {
    ids: [usize; 3],
    x: [T; 3],
    y: [T; 3],
    /// `d N_i / dx` times twice the signed area.
    b: [T; 3],
    /// `d N_i / dy` times twice the signed area.
    c: [T; 3],
    /// Twice the signed area.
    det: T,
    area: T,
}

impl<T: Float> Element<T> {
    fn gradient(&self, w: &[T]) -> (T, T) {
        let v = self.ids.map(|i| at(w, i));
        (dot(self.b, v) / self.det, dot(self.c, v) / self.det)
    }

    fn mean_x(&self) -> T {
        sum(self.x) / T::from_f64(3.0)
    }

    fn mean_y(&self) -> T {
        sum(self.y) / T::from_f64(3.0)
    }

    /// Integral of `u v` for two linear fields given at the corners.
    fn product(&self, u: [T; 3], v: [T; 3]) -> T {
        self.area / T::from_f64(12.0) * (dot(u, v) + sum(u) * sum(v))
    }
}

fn sum<T: Float>(v: [T; 3]) -> T {
    v[0] + v[1] + v[2]
}

fn dot<T: Float>(u: [T; 3], v: [T; 3]) -> T {
    u[0] * v[0] + u[1] * v[1] + u[2] * v[2]
}

/// A checked mesh with its normalization.
struct Mesh<'a, T> {
    nodes: &'a [[T; 2]],
    triangles: &'a [[usize; 3]],
    origin: [T; 2],
    scale: T,
}

impl<T: Float> Mesh<'_, T> {
    fn element(&self, ids: [usize; 3]) -> Element<T> {
        let corners = ids.map(|i| self.local(self.nodes.get(i).copied().unwrap_or(self.origin)));
        let x = corners.map(|p| p[0]);
        let y = corners.map(|p| p[1]);
        let b = [y[1] - y[2], y[2] - y[0], y[0] - y[1]];
        let c = [x[2] - x[1], x[0] - x[2], x[1] - x[0]];
        let det = c[2] * b[1] - c[1] * b[2];
        Element {
            ids,
            x,
            y,
            b,
            c,
            det,
            area: det.abs() * T::HALF,
        }
    }

    /// A point in normalized coordinates.
    fn local(&self, p: [T; 2]) -> [T; 2] {
        let [x, y] = p;
        let [ox, oy] = self.origin;
        [(x - ox) / self.scale, (y - oy) / self.scale]
    }

    fn elements(&self) -> impl Iterator<Item = Element<T>> + '_ {
        self.triangles.iter().map(|&t| self.element(t))
    }
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks the input and finds the size of the mesh and its centroid.
fn check_mesh<'a, T: Float>(
    nodes: &'a [[T; 2]],
    triangles: &'a [[usize; 3]],
) -> Result<Mesh<'a, T>, Error> {
    if nodes.len() < 3 {
        return Err(Error::TooFewVertices { count: nodes.len() });
    }
    if triangles.len() < 2 {
        return Err(invalid("triangles", "at least 2 triangles are needed"));
    }
    if nodes.iter().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("nodes", "a coordinate is not finite"));
    }
    if triangles.iter().flatten().any(|&i| i >= nodes.len()) {
        return Err(invalid("triangles", "a node index is out of range"));
    }
    let base = nodes.first().copied().unwrap_or([T::ZERO; 2]);
    let mut scale = T::ZERO;
    for p in nodes {
        for (&v, &origin) in p.iter().zip(&base) {
            let d = (v - origin).abs();
            if d > scale {
                scale = d;
            }
        }
    }
    if !scale.is_finite() {
        return Err(Error::OutOfRange { name: "nodes" });
    }
    if scale <= T::ZERO {
        return Err(Error::ZeroArea);
    }
    let mut mesh = Mesh {
        nodes,
        triangles,
        origin: base,
        scale,
    };
    let (mut area, mut sx, mut sy) = (T::ZERO, T::ZERO, T::ZERO);
    for e in mesh.elements() {
        let mut longest = T::ZERO;
        for (&b, &c) in e.b.iter().zip(&e.c) {
            let edge = b * b + c * c;
            if edge > longest {
                longest = edge;
            }
        }
        if e.det.abs() <= T::from_f64(8.0) * T::EPSILON * longest {
            return Err(Error::ZeroArea);
        }
        area += e.area;
        sx += e.area * e.mean_x();
        sy += e.area * e.mean_y();
    }
    let [bx, by] = base;
    mesh.origin = [bx + sx / area * scale, by + sy / area * scale];
    Ok(mesh)
}

/// Refuses a mesh with unused nodes or with separate pieces. `mark` has one value for each node.
fn check_connected<T: Float>(triangles: &[[usize; 3]], mark: &mut [T]) -> Result<(), Error> {
    mark.fill(T::ZERO);
    if let Some(first) = triangles.first() {
        add(mark, first[0], T::ONE);
    }
    let mut forward = true;
    loop {
        let mut changed = false;
        let mut spread = |t: &[usize; 3]| {
            if t.iter().any(|&i| at(mark, i) > T::HALF) {
                for &i in t {
                    if at(mark, i) < T::HALF {
                        add(mark, i, T::ONE);
                        changed = true;
                    }
                }
            }
        };
        if forward {
            triangles.iter().for_each(&mut spread);
        } else {
            triangles.iter().rev().for_each(&mut spread);
        }
        if !changed {
            break;
        }
        forward = !forward;
    }
    if mark.iter().any(|&m| m < T::HALF) {
        return Err(invalid(
            "triangles",
            "the mesh has an unused node or separate pieces",
        ));
    }
    Ok(())
}

fn inner<T: Float>(u: &[T], v: &[T]) -> T {
    u.iter().zip(v).fold(T::ZERO, |s, (&a, &b)| s + a * b)
}

/// `s u + t v`, corner by corner.
fn combine<T: Float>(s: T, u: [T; 3], t: T, v: [T; 3]) -> [T; 3] {
    let ([u0, u1, u2], [v0, v1, v2]) = (u, v);
    [s * u0 + t * v0, s * u1 + t * v1, s * u2 + t * v2]
}

/// The element load of the warping function about the centroid.
fn torsion_load<T: Float>(e: &Element<T>) -> [T; 3] {
    // The load is exact: the gradients are constant and x, y are linear.
    let sign = if e.det > T::ZERO { T::HALF } else { -T::HALF };
    let (xm, ym) = (e.mean_x(), e.mean_y());
    combine(sign * ym, e.b, -sign * xm, e.c)
}

/// Solves the Neumann problem with the element load `load` into `w` (normalized coordinates).
/// `rest` holds 4 values for each node. `project` removes the mean of the residual.
fn solve<T: Float>(
    mesh: &Mesh<'_, T>,
    w: &mut [T],
    rest: &mut [T],
    project: bool,
    load: impl Fn(&Element<T>) -> [T; 3],
) -> Result<(), Error> {
    let n = w.len();
    let (r, rest) = rest.split_at_mut(n);
    let (p, rest) = rest.split_at_mut(n);
    let (q, diag) = rest.split_at_mut(n);
    w.fill(T::ZERO);
    r.fill(T::ZERO);
    q.fill(T::ZERO);
    diag.fill(T::ZERO);
    for e in mesh.elements() {
        for (((&i, &b), &c), load) in e.ids.iter().zip(&e.b).zip(&e.c).zip(load(&e)) {
            add(r, i, load);
            add(q, i, load.abs());
            add(diag, i, (b * b + c * c) / (T::from_f64(4.0) * e.area));
        }
    }
    // The size of the load before cancellation: a circle has a load of rounding noise only.
    let reference = inner(q, q);
    let tight = T::from_f64(16.0) * T::EPSILON;
    let target = tight * tight * reference;
    let loose = T::EPSILON * reference;
    for ((p, &r), &d) in p.iter_mut().zip(&*r).zip(&*diag) {
        *p = r / d;
    }
    let mut rz = inner(r, p);
    let limit = n.saturating_mul(10).saturating_add(200);
    for _ in 0..limit {
        if inner(r, r) <= target {
            return Ok(());
        }
        q.fill(T::ZERO);
        for e in mesh.elements() {
            let (gx, gy) = e.gradient(p);
            let half = if e.det > T::ZERO { T::HALF } else { -T::HALF };
            for ((&i, &b), &c) in e.ids.iter().zip(&e.b).zip(&e.c) {
                add(q, i, (b * gx + c * gy) * half);
            }
        }
        let curvature = inner(p, q);
        if curvature <= T::ZERO {
            break;
        }
        let alpha = rz / curvature;
        for (w, &p) in w.iter_mut().zip(&*p) {
            *w += alpha * p;
        }
        for (r, &q) in r.iter_mut().zip(&*q) {
            *r -= alpha * q;
        }
        if project {
            // The matrix has the constants as its null space. A rounding residual in that
            // direction cannot be reduced and would make the iteration diverge.
            let (total, count) = r
                .iter()
                .fold((T::ZERO, T::ZERO), |(s, c), &v| (s + v, c + T::ONE));
            let mean = total / count;
            for r in r.iter_mut() {
                *r -= mean;
            }
        }
        let mut next = T::ZERO;
        for (&r, &d) in r.iter().zip(&*diag) {
            next += r * r / d;
        }
        let beta = next / rz;
        rz = next;
        for ((p, &r), &d) in p.iter_mut().zip(&*r).zip(&*diag) {
            *p = r / d + beta * *p;
        }
    }
    // Rounding can stop the residual above the tight target, mainly in f32.
    if inner(r, r) <= loose {
        Ok(())
    } else {
        Err(Error::OutOfRange {
            name: "warping_function",
        })
    }
}

/// Checks the mesh and the work slice, then solves. Returns the mesh and the nodal warping values.
fn prepare<'a, 'w, T: Float>(
    nodes: &'a [[T; 2]],
    triangles: &'a [[usize; 3]],
    work: &'w mut [T],
) -> Result<(Mesh<'a, T>, &'w mut [T]), Error> {
    let mesh = check_mesh(nodes, triangles)?;
    let needed = fem_work_len(nodes.len());
    let Some(work) = work.get_mut(..needed) else {
        return Err(invalid("work", "shorter than fem_work_len(nodes)"));
    };
    let (w, rest) = work.split_at_mut(nodes.len());
    check_connected(triangles, w)?;
    solve(&mesh, w, rest, false, torsion_load)?;
    Ok((mesh, w))
}

/// `value * scale^power`, refused when it leaves the range of the type.
fn rescale<T: Float>(value: T, scale: T, power: u32, name: &'static str) -> Result<T, Error> {
    let mut out = value;
    for _ in 0..power {
        out = out * scale;
    }
    let lost = out.abs() < T::MIN_POSITIVE && value.abs() > T::EPSILON;
    if out.is_finite() && !lost {
        Ok(out)
    } else {
        Err(Error::OutOfRange { name })
    }
}

/// The Trefftz shear centre in normalized coordinates, relative to the centroid.
fn pole<T: Float>(mesh: &Mesh<'_, T>, w: &[T]) -> Result<[T; 2], Error> {
    let zero = T::ZERO;
    let (mut ixx, mut iyy, mut ixy, mut wx, mut wy) = (zero, zero, zero, zero, zero);
    for e in mesh.elements() {
        let v = e.ids.map(|i| at(w, i));
        ixx += e.product(e.y, e.y);
        iyy += e.product(e.x, e.x);
        ixy += e.product(e.x, e.y);
        wx += e.product(v, e.x);
        wy += e.product(v, e.y);
    }
    let det = ixx * iyy - ixy * ixy;
    if det <= T::EPSILON * ixx * iyy {
        return Err(Error::ZeroArea);
    }
    Ok([(wx * ixy - iyy * wy) / det, (wx * ixx - ixy * wy) / det])
}

/// Saint-Venant torsion constant `J` of a triangulated section, by finite elements.
///
/// # Usage
/// Units: `nodes` in one length unit; the result is in that unit to the fourth power. Valid for a
/// connected mesh of at least 2 triangles of nonzero area, with or without holes (see the
/// [module](self) for the mesh rules and the accuracy). `work` holds at least
/// [`fem_work_len`]`(nodes.len())` values; its content is overwritten.
///
/// Citation: Pilkey (2002), *Analysis and Design of Elastic Beams* (locator: missing; read: none).
///
/// # Examples
/// ```
/// use ricemath_sections::fem::torsion_constant_fem;
/// // A unit square in 4 triangles: a coarse mesh, so J is above the exact 0.1406.
/// let nodes = [[0.0_f64, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5]];
/// let triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
/// let mut work = [0.0; 25];
/// let j = torsion_constant_fem(&nodes, &triangles, &mut work)?;
/// assert!(j > 0.1406 && j < 0.17);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
/// [`shear_centre_trefftz`], [`warping_constant_fem`], [`crate::torsion`].
///
/// # Errors
/// [`Error::TooFewVertices`] below 3 nodes; [`Error::InvalidInput`] for fewer than 2 triangles, a
/// non-finite coordinate, a bad index, a short `work` or a disconnected mesh; [`Error::ZeroArea`]
/// for a triangle without area; [`Error::OutOfRange`] when the result leaves the range of `T` or
/// the solver does not converge.
///
/// # References
///
/// algorithm; `pilkey2002` (Pilkey, 2002), algorithm, locator missing, not read (no source text was read). Method: `docs/methods/fem.md#torsion_constant_fem`. Open gap: finite-element method written from the boundary-value problem; the books of the register were not read (read: none).
pub fn torsion_constant_fem<T: Float>(
    nodes: &[[T; 2]],
    triangles: &[[usize; 3]],
    work: &mut [T],
) -> Result<T, Error> {
    let (mesh, w) = prepare(nodes, triangles, work)?;
    let mut j = T::ZERO;
    for e in mesh.elements() {
        // A sum of positive parts, so a thin section does not cancel.
        let (gx, gy) = e.gradient(w);
        let (xm, ym) = (e.mean_x(), e.mean_y());
        let dx = e.x.map(|x| x - xm);
        let dy = e.y.map(|y| y - ym);
        j += e.area * ((gx - ym) * (gx - ym) + (gy + xm) * (gy + xm))
            + e.product(dx, dx)
            + e.product(dy, dy);
    }
    rescale(j, mesh.scale, 4, "torsion_constant")
}

/// Shear centre `[x, y]` of a triangulated section by Trefftz's definition, by finite elements.
///
/// # Usage
/// Units: `nodes` in one length unit; the result is in that unit, in the frame of `nodes` (not
/// relative to the centroid). Valid for a connected mesh of at least 2 triangles of nonzero area,
/// with or without holes. `work` holds at least [`fem_work_len`]`(nodes.len())` values.
///
/// Citation: Pilkey (2002), *Analysis and Design of Elastic Beams* (locator: missing; read: none).
///
/// # Examples
/// ```
/// use ricemath_sections::fem::shear_centre_trefftz;
/// let nodes = [[0.0_f64, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5]];
/// let triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
/// let mut work = [0.0; 25];
/// let [x, y] = shear_centre_trefftz(&nodes, &triangles, &mut work)?;
/// assert!((x - 0.5).abs() < 1e-12 && (y - 0.5).abs() < 1e-12);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
/// [`torsion_constant_fem`], [`warping_constant_fem`].
///
/// # Errors
/// The errors of [`torsion_constant_fem`].
///
/// # References
///
/// algorithm; `pilkey2002` (Pilkey, 2002), algorithm, locator missing, not read (no source text was read). Method: `docs/methods/fem.md#shear_centre_trefftz`. Open gap: finite-element method written from the boundary-value problem; the books of the register were not read (read: none).
pub fn shear_centre_trefftz<T: Float>(
    nodes: &[[T; 2]],
    triangles: &[[usize; 3]],
    work: &mut [T],
) -> Result<[T; 2], Error> {
    let (mesh, w) = prepare(nodes, triangles, work)?;
    let local = pole(&mesh, w)?;
    let [ox, oy] = mesh.origin;
    let [x, y] = local;
    let out = [ox + x * mesh.scale, oy + y * mesh.scale];
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err(Error::OutOfRange {
            name: "shear_centre",
        })
    }
}

/// Warping constant `Cw` of a triangulated section about its Trefftz shear centre, by finite
/// elements.
///
/// # Usage
/// Units: `nodes` in one length unit; the result is in that unit to the sixth power. Valid for a
/// connected mesh of at least 2 triangles of nonzero area, with or without holes. A hole is treated
/// by the boundary condition on its edge. A closed or compact section has a small `Cw`, which
/// needs a fine mesh. `work` holds at least [`fem_work_len`]`(nodes.len())` values.
///
/// Citation: Pilkey (2002), *Analysis and Design of Elastic Beams* (locator: missing; read: none).
///
/// # Examples
/// ```
/// use ricemath_sections::fem::warping_constant_fem;
/// let nodes = [[0.0_f64, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0], [1.0, 0.5]];
/// let triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
/// let mut work = [0.0; 25];
/// assert!(warping_constant_fem(&nodes, &triangles, &mut work)? >= 0.0);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
/// [`shear_centre_trefftz`], [`crate::i_shape::IShape::warping_constant`].
///
/// # Errors
/// The errors of [`torsion_constant_fem`].
///
/// # References
///
/// algorithm; `pilkey2002` (Pilkey, 2002), algorithm, locator missing, not read (no source text was read). Method: `docs/methods/fem.md#warping_constant_fem`. Open gap: finite-element method written from the boundary-value problem; the books of the register were not read (read: none).
pub fn warping_constant_fem<T: Float>(
    nodes: &[[T; 2]],
    triangles: &[[usize; 3]],
    work: &mut [T],
) -> Result<T, Error> {
    let (mesh, w) = prepare(nodes, triangles, work)?;
    let [xs, ys] = pole(&mesh, w)?;
    // Move the pole to the shear centre, node by node.
    for (value, &p) in w.iter_mut().zip(mesh.nodes) {
        let [x, y] = mesh.local(p);
        *value += xs * y - ys * x;
    }
    let (mut area, mut first) = (T::ZERO, T::ZERO);
    for e in mesh.elements() {
        area += e.area;
        first += e.area * sum(e.ids.map(|i| at(w, i))) / T::from_f64(3.0);
    }
    let mean = first / area;
    let mut cw = T::ZERO;
    for e in mesh.elements() {
        let v = e.ids.map(|i| at(w, i) - mean);
        cw += e.product(v, v);
    }
    rescale(cw, mesh.scale, 6, "warping_constant")
}

/// Number of values the work slice of the shear-area functions must hold (saturating).
///
/// # Usage
/// Size the `work` argument of those functions; a count without unit, for every `nodes`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_sections::fem::shear_work_len(4), 28);
/// ```
///
/// # See also
/// [`fem_work_len`]. Citation: none (an implementation detail of this crate).
///
/// # References
///
/// definition. Method: `docs/methods/fem.md#shear_work_len`.
#[must_use]
pub const fn shear_work_len(nodes: usize) -> usize {
    nodes.saturating_mul(7)
}

/// Shear areas and shear coefficients of a section.
///
/// # Usage
/// Units: `asy` and `asz` are in the length unit of the mesh squared; `ky` and `kz` have no unit
/// (shear area divided by the area of the mesh). Valid as the result of a shear-area function.
///
/// Citation: Cowper (1966), *Journal of Applied Mechanics* (locator: missing; read: none).
///
/// # Examples
/// ```
/// let s = ricemath_sections::fem::ShearAreas { asy: 5.0, asz: 5.0, ky: 0.5, kz: 0.5 };
/// assert!(s.asy / s.ky > 9.0);
/// ```
///
/// # See also
/// [`torsion_constant_fem`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShearAreas<T> {
    /// Shear area for a force along the first coordinate.
    pub asy: T,
    /// Shear area for a force along the second coordinate.
    pub asz: T,
    /// Shear coefficient `asy / area`.
    pub ky: T,
    /// Shear coefficient `asz / area`.
    pub kz: T,
}

/// Calls `f(x, y, weight)` at the points of a rule that is exact to degree 4 on the triangle
/// (the product of two 3-point Gauss-Legendre rules on the collapsed square).
fn quadrature<T: Float>(e: &Element<T>, mut f: impl FnMut(T, T, T)) {
    let d = T::from_f64(0.15).sqrt();
    let side = T::from_f64(5.0) / T::from_f64(18.0);
    let middle = T::from_f64(4.0) / T::from_f64(9.0);
    let rule = [(T::HALF - d, side), (T::HALF, middle), (T::HALF + d, side)];
    let double = e.area + e.area;
    for (u, wu) in rule {
        for (v, wv) in rule {
            let n = [T::ONE - u, u * (T::ONE - v), u * v];
            f(dot(n, e.x), dot(n, e.y), double * u * wu * wv);
        }
    }
}

/// The quadratic field with `curl = bx - ay` and no divergence.
fn particular<T: Float>(a: T, b: T, x: T, y: T) -> [T; 2] {
    [a * y * y * T::HALF, b * x * x * T::HALF]
}

/// The shear area (normalized) of the force along `unit`, for the axial stress rate `a x + b y`.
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
    let visit = |f: &mut dyn FnMut(T, [[T; 2]; 4])| {
        for e in mesh.elements() {
            let ((g0x, g0y), (g1x, g1y)) = (e.gradient(f0), e.gradient(f1));
            let (wx, wy) = e.gradient(torsion);
            quadrature(&e, |x, y, weight| {
                let [hx, hy] = particular(a, b, x, y);
                let stress = [g0x + mu * (g1x + hx), g0y + mu * (g1y + hy)];
                f(weight, [[x, y], [g0x, g0y], stress, [wx, wy]]);
            });
        }
    };
    // The torsion part of the stress: c times (grad w + (-y, x)).
    let (mut cross, mut polar) = (T::ZERO, T::ZERO);
    visit(&mut |weight, [[x, y], _, [sx, sy], [wx, wy]]| {
        let (tx, ty) = (wx - y, wy + x);
        cross += weight * (sx * tx + sy * ty);
        polar += weight * (tx * tx + ty * ty);
    });
    let c = cross / polar;
    let mut total = if cowper { T::ONE / area } else { T::ZERO };
    visit(&mut |weight, [[x, y], [g0x, g0y], [sx, sy], [wx, wy]]| {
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

/// Shear areas of a triangulated section by the strain-energy method (Pilkey), by finite elements.
///
/// # Usage
/// Units: `nodes` in one length unit; the shear areas are in that unit squared; the coefficients
/// and `poisson_ratio` have no unit. Valid for `-1 < poisson_ratio <= 0.5` and a connected mesh of
/// at least 2 triangles of nonzero area, with or without holes (see the [module](self) for the
/// axes and the mesh rules). `work` holds at least [`shear_work_len`]`(nodes.len())` values.
///
/// Citation: Pilkey (2002), *Analysis and Design of Elastic Beams* (locator: missing; read: none).
///
/// # Examples
/// ```
/// use ricemath_sections::fem::shear_areas_pilkey;
/// let nodes = [[0.0_f64, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5]];
/// let triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
/// let mut work = [0.0; 35];
/// let s = shear_areas_pilkey(&nodes, &triangles, 0.3, &mut work)?;
/// assert!((s.asy - s.asz).abs() < 1e-9 && s.ky > 0.5 && s.ky <= 1.01);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
/// [`shear_areas_cowper`].
///
/// # Errors
/// [`Error::InvalidInput`] for a `poisson_ratio` outside the range or a short `work`; else the
/// errors of [`torsion_constant_fem`].
///
/// # References
///
/// algorithm; `pilkey2002` (Pilkey, 2002), algorithm, locator missing, not read (no source text was read). Method: `docs/methods/fem.md#shear_areas_pilkey`. Open gap: finite-element method written from the boundary-value problem; the books of the register were not read (read: none).
pub fn shear_areas_pilkey<T: Float>(
    nodes: &[[T; 2]],
    triangles: &[[usize; 3]],
    poisson_ratio: T,
    work: &mut [T],
) -> Result<ShearAreas<T>, Error> {
    shear_areas(nodes, triangles, poisson_ratio, work, false)
}

/// Shear areas of a triangulated section by Cowper's definition, by finite elements.
///
/// # Usage
/// Units, axes, valid range and `work` as for [`shear_areas_pilkey`].
///
/// Citation: Cowper (1966), The shear coefficient in Timoshenko's beam theory, *Journal of Applied
/// Mechanics* (locator: missing; read: none).
///
/// # Examples
/// ```
/// use ricemath_sections::fem::shear_areas_cowper;
/// let nodes = [[0.0_f64, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5]];
/// let triangles = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
/// let mut work = [0.0; 35];
/// let s = shear_areas_cowper(&nodes, &triangles, 0.3, &mut work)?;
/// assert!((s.asy - s.asz).abs() < 1e-9 && s.ky > 0.5 && s.ky <= 1.01);
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
/// [`shear_areas_pilkey`].
///
/// # Errors
/// The errors of [`shear_areas_pilkey`].
///
/// # References
///
/// algorithm; `cowper1966` (Cowper, 1966), formula, locator missing, not read (no source text was read). Method: `docs/methods/fem.md#shear_areas_cowper`. Open gap: finite-element method written from the boundary-value problem; the books of the register were not read (read: none).
pub fn shear_areas_cowper<T: Float>(
    nodes: &[[T; 2]],
    triangles: &[[usize; 3]],
    poisson_ratio: T,
    work: &mut [T],
) -> Result<ShearAreas<T>, Error> {
    shear_areas(nodes, triangles, poisson_ratio, work, true)
}
