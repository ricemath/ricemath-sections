//! The float trait of the crate: the operations that the section formulas need, for `f32`
//! and `f64`.
//!
//! Design point S1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `sin`, `cos`, `atan2`,
//! `hypot`, `exp`, `tanh`, `mul_add`) goes through the crate `libm`, so a function gives the
//! same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

mod private {
    #[cfg(not(feature = "simd"))]
    impl Sealed for f32 {}
    #[cfg(not(feature = "simd"))]
    impl Sealed for f64 {}

    /// Hidden per-type hook to the lane kernels of the batch API.
    pub trait Sealed: Sized {
        #[cfg(feature = "simd")]
        fn simd_edge(v: [&[Self]; 6], lanes: &mut [[Self; 10]]);
        #[cfg(feature = "simd")]
        fn simd_scale(lanes: &mut [[Self; 10]]);
        #[cfg(feature = "simd")]
        fn simd_rect(bh: (&[Self], &[Self]), out: [&mut [Self]; 7]);
    }
    #[cfg(feature = "simd")]
    macro_rules! hook {
        ($t:ty, $edge:ident, $scale:ident, $rect:ident) => {
            impl Sealed for $t {
                fn simd_edge(v: [&[Self]; 6], lanes: &mut [[Self; 10]]) {
                    crate::simd::$edge(v, lanes);
                }
                fn simd_scale(lanes: &mut [[Self; 10]]) {
                    crate::simd::$scale(lanes);
                }
                fn simd_rect(bh: (&[Self], &[Self]), out: [&mut [Self]; 7]) {
                    crate::simd::$rect(bh, out);
                }
            }
        };
    }
    #[cfg(feature = "simd")]
    hook!(f32, edge_f32, scale_f32, rect_f32);
    #[cfg(feature = "simd")]
    hook!(f64, edge_f64, scale_f64, rect_f64);
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// Precision (owner decision D45): every function of the crate computes in the caller's type
/// `T` of this trait; `from_f64` rounds an f64 coefficient once to `T`.
///
/// # Examples
///
/// ```
/// use ricemath_sections::Float;
/// fn half_area<T: Float>(width: T, height: T) -> T {
///     width * height / T::TWO
/// }
/// assert_eq!(half_area(3.0_f64, 4.0), 6.0);
/// assert_eq!(half_area(3.0_f32, 4.0), 6.0);
/// assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 0.5.
    const HALF: Self;
    /// The value of the type nearest to pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    #[must_use]
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The angle of the point `(x, y)` = `(other, self)`, in `[-pi, pi]` (libm).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The hyperbolic tangent (libm).
    #[must_use]
    fn tanh(self) -> Self;
    /// `self * a + b` with one rounding (libm).
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

/// Native rounding is part of `Float::from_f64`, including overflow and subnormals.
#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "Float requires native f64-to-f32 rounding, including overflow and subnormals"
)]
fn round_f32(v: f64) -> f32 {
    v as f32
}

macro_rules! impl_float {
    ($t:ident, $bits:ty, $from_f64:path, $sqrt:path, $sin:path, $cos:path, $atan2:path, $hypot:path, $exp:path,
     $tanh:path, $fma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const EPSILON: Self = <$t>::EPSILON;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from_f64(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                // Every u32 is exact in f64, so only the final f32 conversion rounds.
                Self::from_f64(f64::from(v))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                $atan2(self, other)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn tanh(self) -> Self {
                $tanh(self)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $fma(self, a, b)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    round_f32,
    libm::sqrtf,
    libm::sinf,
    libm::cosf,
    libm::atan2f,
    libm::hypotf,
    libm::expf,
    libm::tanhf,
    libm::fmaf
);
impl_float!(
    f64,
    u64,
    core::convert::identity,
    libm::sqrt,
    libm::sin,
    libm::cos,
    libm::atan2,
    libm::hypot,
    libm::exp,
    libm::tanh,
    libm::fma
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sin(0.0_f32), 0.0);
        assert_eq!(Float::cos(0.0_f64), 1.0);
        assert_eq!(Float::atan2(0.0_f64, 1.0), 0.0);
        assert_eq!(Float::hypot(3.0_f32, 4.0), 5.0);
        assert_eq!(Float::exp(0.0_f64), 1.0);
        assert_eq!(Float::tanh(0.0_f32), 0.0);
        assert_eq!(Float::mul_add(2.0_f64, 3.0, 1.0), 7.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn constants_conversions_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_u32(7), 7.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(
            <f32 as Float>::PI.to_bits(),
            core::f32::consts::PI.to_bits()
        );
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
    }
}
