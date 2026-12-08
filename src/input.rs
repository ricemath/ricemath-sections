//! The error type of every function, and the shared input checks.
//!
//! Design point S4 (`PLAN.md`). The checks are crate-internal: a shape row calls them in the
//! order of the parameters of its constructor, so the first bad parameter names the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// # Examples
///
/// ```
/// use ricemath_sections::{Error, Rectangle};
/// let err = Rectangle::new(-1.0_f64, 2.0).unwrap_err();
/// assert!(matches!(err, Error::InvalidInput { name: "width", .. }));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, not greater than 0, or in a wrong relation to
    /// another input (for example a wall thickness that is not less than half of the outer
    /// dimension).
    InvalidInput {
        /// The name of the input (`"width"`, `"thickness"`, `"vertices"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// A polygon has fewer than 3 vertices.
    TooFewVertices {
        /// The number of vertices given.
        count: usize,
    },
    /// The area is 0 (a polygon with collinear vertices, or a composite whose weighted area is
    /// not greater than 0).
    ZeroArea,
    /// The inputs are valid, but a result is not finite in the float type, or a positive
    /// result is below the smallest normal value of the type (very large or very small
    /// dimensions).
    OutOfRange {
        /// The name of the first result field that is out of range (`"ixx"`, ...).
        name: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::TooFewVertices { count } => {
                write!(f, "a polygon needs at least 3 vertices, got {count}")
            }
            Self::ZeroArea => write!(f, "the area is 0"),
            Self::OutOfRange { name } => {
                write!(f, "result {name} is out of the range of the float type")
            }
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite and greater than 0 (a length).
pub(crate) fn check_length<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite (an offset or an angle).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v < bound` (an inner dimension and its outer dimension). Both are checked
/// lengths. The error names `name`.
pub(crate) fn check_less<T: Float>(name: &'static str, v: T, bound: T) -> Result<(), Error> {
    if v < bound {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be less than the dimension that holds it",
        })
    }
}

/// Checks that a wall thickness `t` is less than half of the dimension `dim` it sits in
/// (`t + t < dim`, exact in binary arithmetic). Both are checked lengths.
pub(crate) fn check_wall<T: Float>(name: &'static str, t: T, dim: T) -> Result<(), Error> {
    if t + t < dim {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be less than half of the dimension it sits in",
        })
    }
}

/// Returns `v` when it is finite and not below the smallest normal value (a positive result
/// field), else [`Error::OutOfRange`] with `name`.
pub(crate) fn positive<T: Float>(name: &'static str, v: T) -> Result<T, Error> {
    if v.is_finite() && v >= T::MIN_POSITIVE {
        Ok(v)
    } else {
        Err(Error::OutOfRange { name })
    }
}

/// Returns `v` when it is finite, else [`Error::OutOfRange`] with `name`.
pub(crate) fn finite<T: Float>(name: &'static str, v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::OutOfRange { name })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_length, check_less, check_wall, finite, positive};

    #[test]
    fn checks() {
        assert_eq!(check_length("width", 1.0_f64), Ok(()));
        assert!(matches!(
            check_length("width", 0.0_f64),
            Err(Error::InvalidInput { name: "width", .. })
        ));
        assert!(check_length("width", f32::NAN).is_err());
        assert!(check_length("width", f64::INFINITY).is_err());
        assert!(check_finite("dx", -3.0_f64).is_ok());
        assert!(check_finite("dx", f64::NAN).is_err());
        assert!(check_less("inner_width", 1.0_f64, 2.0).is_ok());
        assert!(check_less("inner_width", 2.0_f64, 2.0).is_err());
        assert!(check_wall("thickness", 0.25_f32, 1.0).is_ok());
        assert!(check_wall("thickness", 0.5_f64, 1.0).is_err());
        assert!(check_wall("thickness", f64::MAX, f64::MAX).is_err());
        assert_eq!(positive("ixx", 2.0_f64), Ok(2.0));
        assert!(matches!(
            positive("ixx", f32::MIN_POSITIVE / 2.0),
            Err(Error::OutOfRange { name: "ixx" })
        ));
        assert!(positive("ixx", f64::INFINITY).is_err());
        assert_eq!(finite("cx", -1.0_f64), Ok(-1.0));
        assert!(finite("cx", f64::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "width",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input width: x");
        assert_eq!(
            Error::TooFewVertices { count: 2 }.to_string(),
            "a polygon needs at least 3 vertices, got 2"
        );
        assert_eq!(Error::ZeroArea.to_string(), "the area is 0");
        assert_eq!(
            Error::OutOfRange { name: "ixx" }.to_string(),
            "result ixx is out of the range of the float type"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
