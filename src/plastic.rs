//! The plastic neutral axes (equal-area lines) and the plastic moduli of a simple polygon,
//! without allocation.
//!
//! The local origin is the first vertex. The area and the first moment of the part of the
//! polygon on one side of a line are boundary integrals over the parts of the edges on that
//! side. Each equal-area line is found by a bisection to the last bits.
//!
//! Source: textbook closed forms; no source text was read (`read: none`). See
//! `spec/polygon_plastic.yaml`.

use crate::float::Float;
use crate::input::{Error, check_finite, finite, positive};
use crate::section::Plastic;

/// Computes the plastic moduli and the plastic neutral axes of a simple polygon, in the
/// coordinate frame of the caller.
///
/// Vertices follow the boundary in either order; the closing edge is implicit.
/// Self-intersection is not checked.
///
/// `y_pna` is the line `y = c` with half of the area below it, and `zpx` is the sum of the
/// first moments about that line of the parts below and above it. For the part below, with
/// `u = c - y`, each edge or part of an edge with `y <= c` adds `(xa+xb)*(yb-ya)/2` to the
/// area and `(yb-ya)*(2*xa*ua+xa*ub+xb*ua+2*xb*ub)/6` to the first moment. `x_pna` and
/// `zpy` are the same with x and y exchanged.
///
/// Precision (owner decision D45): a general algorithm. It computes in the caller's type `T`; no step computes in f64.
///
/// # Usage
///
/// Use for plastic moduli (length cubed) and equal-area axis coordinates
/// (length); use [`crate::polygon()`] for area and elastic properties. Give at
/// least three finite `[x, y]` vertices in one length unit, ordered along a
/// simple boundary with nonzero area; either winding is accepted and closure
/// is implicit. Self-intersections are not checked; do not pass a hole as
/// an extra loop.
///
/// # Errors
///
/// Checks, in order: [`Error::TooFewVertices`] for fewer than three vertices,
/// [`Error::InvalidInput`] (name `"vertices"`) for a nonfinite coordinate, and
/// [`Error::ZeroArea`] for zero computed area. [`Error::OutOfRange`] indicates a
/// nonfinite result or a modulus below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_sections::polygon_plastic;
/// let p = polygon_plastic(&[[0.0_f64, 0.0], [2.0, 0.0], [2.0, 4.0], [0.0, 4.0]])?;
/// assert_eq!((p.zpx, p.zpy), (8.0, 4.0));
/// assert_eq!((p.x_pna, p.y_pna), (1.0, 2.0));
/// # Ok::<(), ricemath_sections::Error>(())
/// ```
///
/// # See also
///
/// [`crate::polygon()`] computes area and elastic properties without plastic moduli;
/// [`crate::Rectangle::new`] provides both kinds for a rectangle.
///
/// # References
///
/// textbook; `gere_goodno` (Gere and Goodno, unknown), algorithm, locator missing, not read (no source text was read). Method: `docs/methods/plastic.md#polygon_plastic`. Open gap: no source text was read (read: none) and no full derivation is written here; the closed form is in the spec.
pub fn polygon_plastic<T: Float>(vertices: &[[T; 2]]) -> Result<Plastic<T>, Error> {
    let n = vertices.len();
    if n < 3 {
        return Err(Error::TooFewVertices { count: n });
    }
    for &[x, y] in vertices {
        check_finite("vertices", x)?;
        check_finite("vertices", y)?;
    }
    let &[ox, oy] = vertices.first().ok_or(Error::TooFewVertices { count: n })?;
    let local = |i: usize| {
        let &[x, y] = vertices
            .get(i)
            .ok_or(Error::OutOfRange { name: "vertices" })?;
        Ok((x - ox, y - oy))
    };
    let mut a2 = T::ZERO;
    for i in 0..n {
        let (x0, y0) = local(i)?;
        let (x1, y1) = local((i + 1) % n)?;
        a2 += x0 * y1 - x1 * y0;
    }
    if a2 / T::TWO == T::ZERO {
        return Err(Error::ZeroArea);
    }
    // An area that overflowed cannot steer the bisection.
    finite("zpx", a2)?;
    let clockwise = a2 < T::ZERO;
    if clockwise {
        a2 = -a2;
    }
    let half = a2 / T::from_f64(4.0);
    // The vertices in counterclockwise order, and the same with x and y exchanged.
    let ccw = |i: usize| local(if clockwise { n - 1 - i } else { i });
    let exchanged = |i: usize| {
        let (x, y) = ccw(n - 1 - i)?;
        Ok((y, x))
    };
    let (y_c, zpx) = equal_area_line(n, &ccw, half)?;
    let (x_c, zpy) = equal_area_line(n, &exchanged, half)?;
    Ok(Plastic {
        zpx: positive("zpx", zpx)?,
        zpy: positive("zpy", zpy)?,
        x_pna: finite("x_pna", ox + x_c)?,
        y_pna: finite("y_pna", oy + y_c)?,
    })
}

/// The area, and the first moment about the line `y = c`, of the part with `y <= c` of the
/// counterclockwise polygon with the `n` vertices `q(i)`.
fn below<T: Float, F: Fn(usize) -> Result<(T, T), Error>>(
    n: usize,
    q: &F,
    c: T,
) -> Result<(T, T), Error> {
    let six = T::from_f64(6.0);
    let (mut area, mut moment) = (T::ZERO, T::ZERO);
    for i in 0..n {
        let (mut xa, mut ya) = q(i)?;
        let (mut xb, mut yb) = q((i + 1) % n)?;
        // The cut along y = c adds nothing, and a horizontal edge gives nothing (dy = 0).
        if (ya > c && yb > c) || ya == yb {
            continue;
        }
        if ya > c {
            xa = xb + (xa - xb) * ((c - yb) / (ya - yb));
            ya = c;
        } else if yb > c {
            xb = xa + (xb - xa) * ((c - ya) / (yb - ya));
            yb = c;
        }
        let dy = yb - ya;
        let (ua, ub) = (c - ya, c - yb);
        area += (xa + xb) * dy / T::TWO;
        moment += dy * (T::TWO * xa * ua + xa * ub + xb * ua + T::TWO * xb * ub) / six;
    }
    Ok((area, moment))
}

/// The line `y = c` with the area `half` below it (the upper end of the last bracket of the
/// bisection), and the plastic modulus about it.
fn equal_area_line<T: Float, F: Fn(usize) -> Result<(T, T), Error>>(
    n: usize,
    q: &F,
    half: T,
) -> Result<(T, T), Error> {
    let (_, first) = q(0)?;
    let (mut lo, mut hi) = (first, first);
    for i in 1..n {
        let (_, y) = q(i)?;
        if y < lo {
            lo = y;
        }
        if y > hi {
            hi = y;
        }
    }
    loop {
        let mid = (lo + hi) / T::TWO;
        if lo < mid && mid < hi {
            if below(n, q, mid)?.0 < half {
                lo = mid;
            } else {
                hi = mid;
            }
        } else {
            break;
        }
    }
    // The part above the line is the part below it of the polygon mirrored in y.
    let mirror = |i: usize| {
        let (x, y) = q(n - 1 - i)?;
        Ok((x, -y))
    };
    Ok((hi, below(n, q, hi)?.1 + below(n, &mirror, -hi)?.1))
}
