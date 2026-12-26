//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions of the crate do not use this module. A `_u` function takes one
//! [`Measured`] (value and standard deviation) for each real input, in the order of the plain
//! function, and gives the plain result with its standard deviation. The value has the same
//! bits as the plain result. The standard deviation is the first-order propagation
//! `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])` (g: partial derivatives, u: standard deviations,
//! r: correlation matrix, identity when none is given). A standard deviation of 0 is an exact
//! input. The derivatives are exact formulas; f32 forms calculate them in f64 and round once.
//!
//! ```
//! use ricemath_sections::torsion::{torsion_circle, torsion_circle_u};
//! use ricemath_sections::uncertain::Measured;
//! let plain = torsion_circle(10.0_f64)?;
//! let u = torsion_circle_u(Measured::new(10.0_f64, 0.1)?)?;
//! assert_eq!(u.value.to_bits(), plain.to_bits());
//! assert!(u.std_dev > 0.0 && u.warning.is_none());
//! # Ok::<(), Box<dyn core::error::Error>>(())
//! ```
use crate::{Error, Float};
use core::fmt;

/// A measured number: a value and its standard deviation (0 is exact).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number: a value and its standard deviation.
    ///
    /// # Usage
    ///
    /// Give one for each real input of a `_u` function. The value is not checked here: the
    /// function that receives it checks the range, as the plain call does.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::uncertain::Measured;
    /// let d = Measured::new(10.0_f64, 0.1)?;
    /// assert_eq!((d.value(), d.std_dev()), (10.0, 0.1));
    /// assert!(Measured::new(10.0_f64, -0.1).is_err());
    /// # Ok::<(), ricemath_sections::uncertain::UncertainError>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] for a number without uncertainty.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/uncertain.md#measurednew`.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev >= T::ZERO && std_dev.is_finite() {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Use for an input that has no uncertainty; its gradient is still given by `_propagate`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`] for a number with a standard deviation.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/uncertain.md#measuredexact`.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Reads back the value given to [`Measured::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).value(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`] reads the standard deviation.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/uncertain.md#measured-accessors`.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads back the standard deviation given to [`Measured::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sections::uncertain::Measured;
    /// assert_eq!(Measured::new(3.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`] reads the value.
    ///
    /// # References
    ///
    /// definition. Method: `docs/methods/uncertain.md#measured-accessors`.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The value plus or minus 2 standard deviations of an input leaves its range, or a
    /// formula seam (a corner) is that near.
    NearLimit,
}

/// A warning of a result. The result is complete; the warning names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value: the same bits as the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, or none.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

impl core::error::Error for Unavailable {}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when unknown).
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output (or every output) is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error for the nominal values.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient (the
/// partial derivative for every input, also for an exact input).
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

/// Inputs of a propagation, in f64.
pub(crate) struct Prep<const N: usize> {
    pub(crate) v: [f64; N],
    pub(crate) sd: [f64; N],
    pub(crate) r: Option<[[f64; N]; N]>,
}

const TOL: f64 = 1e-12;

/// Checks the standard deviations and the correlation matrix; converts to f64.
pub(crate) fn prep<T: Float, const N: usize>(
    values: &[T; N],
    std_dev: &[T; N],
    corr: Option<&[[T; N]; N]>,
    names: [&'static str; N],
) -> Result<Prep<N>, UncertainError> {
    let mut v = [0.0; N];
    let mut sd = [0.0; N];
    for (i, name) in names.iter().enumerate() {
        let s = std_dev.get(i).map_or(f64::NAN, |x| x.to_f64());
        if !(s >= 0.0 && s.is_finite()) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        if let (Some(a), Some(b)) = (v.get_mut(i), values.get(i)) {
            *a = b.to_f64();
        }
        if let Some(a) = sd.get_mut(i) {
            *a = s;
        }
    }
    let r = match corr {
        None => None,
        Some(c) => {
            let mut m = [[0.0; N]; N];
            for (mi, ci) in m.iter_mut().zip(c.iter()) {
                for (a, b) in mi.iter_mut().zip(ci.iter()) {
                    *a = b.to_f64();
                }
            }
            check_corr(&m)?;
            Some(m)
        }
    };
    Ok(Prep { v, sd, r })
}

/// The element `m[i][j]`, or NaN when an index is out of range (never so for `i, j < N`).
fn el<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// The element `v[i]`, or NaN when out of range (never so for `i < N`).
fn at<const N: usize>(v: &[f64; N], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

fn bad(reason: &'static str) -> UncertainError {
    UncertainError::BadCorrelation { reason }
}

/// Refuses a matrix that is not symmetric, has a diagonal other than 1 or is not positive
/// semidefinite (Cholesky with a tolerance).
fn check_corr<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    for i in 0..N {
        for j in 0..N {
            let (a, b) = (el(r, i, j), el(r, j, i));
            if (a - b).is_nan() || (a - b).abs() > TOL {
                return Err(bad("is not symmetric"));
            }
        }
        let rii = el(r, i, i);
        if (rii - 1.0).is_nan() || (rii - 1.0).abs() > TOL {
            return Err(bad("has a diagonal other than 1"));
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = el(r, j, j);
        for k in 0..j {
            let x = el(&l, j, k);
            d -= x * x;
        }
        if d < -1e-9 {
            return Err(bad("is not positive semidefinite"));
        }
        let piv = if d > TOL { libm::sqrt(d) } else { 0.0 };
        for i in (j + 1)..N {
            let mut s = el(r, i, j);
            for k in 0..j {
                s -= el(&l, i, k) * el(&l, j, k);
            }
            if piv > 0.0 {
                if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *c = s / piv;
                }
            } else if s.abs() > 1e-9 {
                return Err(bad("is not positive semidefinite"));
            }
        }
        if let Some(c) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *c = piv;
        }
    }
    Ok(())
}

/// The variance `sum g[i] g[j] u[i] u[j] r[i][j]` (never below 0).
pub(crate) fn variance<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut s = 0.0;
    for i in 0..N {
        for j in 0..N {
            let rij = match r {
                Some(m) => el(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            s += at(g, i) * at(g, j) * at(u, i) * at(u, j) * rij;
        }
    }
    if s > 0.0 { s } else { 0.0 }
}

/// The standard deviation of the gradient `g`.
pub(crate) fn std_of<const N: usize>(g: &[f64; N], p: &Prep<N>) -> f64 {
    libm::sqrt(variance(g, &p.sd, p.r.as_ref()))
}

/// A warning `near_limit` for `input`.
pub(crate) fn near(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}

/// True when `value - 2 sd` reaches 0 (the lower end of a positive range).
pub(crate) fn near_zero(value: f64, sd: f64) -> bool {
    value - 2.0 * sd <= 0.0
}

/// The reason of an output that is not finite.
pub(crate) const NOT_FINITE: Unavailable = Unavailable {
    reason: "the derivative or std_dev is not finite",
};

/// Builds an output from a value, a gradient and a standard deviation.
pub(crate) fn finish<T: Float>(value: T, std_dev: f64, warning: Option<Warning>) -> Field<T> {
    if !std_dev.is_finite() {
        return Err(NOT_FINITE);
    }
    Ok(Uncertain {
        value,
        std_dev: T::from_f64(std_dev),
        warning,
    })
}

/// Builds the result of a function with one output.
pub(crate) fn single<T: Float, const N: usize>(
    value: T,
    grad: [f64; N],
    std_dev: f64,
    warning: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError> {
    if !grad.iter().all(|x| x.is_finite()) {
        return Err(UncertainError::Unavailable(NOT_FINITE));
    }
    let output = finish(value, std_dev, warning).map_err(UncertainError::Unavailable)?;
    Ok(Propagated {
        output,
        gradient: grad.map(T::from_f64),
    })
}
