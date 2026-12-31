//! The input types of the `_ratio` forms: a pair and a `Fraction` of the same value are equal.

use ricemath_sections::{ExactNumber, Fraction};

#[test]
fn pair_one_third_equals_fraction_one_third() {
    let pair = (1_i64, 3_i64).to_fraction();
    let fraction = Fraction::new(1, 3);
    assert!(pair.is_some());
    assert_eq!(pair, fraction);
}

#[test]
fn integer_past_f64_limit_is_refused() {
    assert_eq!((9_007_199_254_740_992_i64 + 1).to_f64(), None);
    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
}
