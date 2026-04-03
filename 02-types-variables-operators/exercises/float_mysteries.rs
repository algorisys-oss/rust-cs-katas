/// # Float Mysteries
///
/// Explore floating-point quirks: imprecision, NaN, and safe comparison.
///
/// ## Functions to implement:
/// - `almost_equal(a, b, epsilon)` -> bool — compare floats within tolerance
/// - `sum_tenths()` -> f64 — add 0.1 ten times and return the result
/// - `is_nan(x)` -> bool — check if a value is NaN
/// - `safe_divide(a, b)` -> Option<f64> — return None for zero divisor
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Return true if `a` and `b` are within `epsilon` of each other.
///
/// Hint: use `(a - b).abs() < epsilon`
fn almost_equal(a: f64, b: f64, epsilon: f64) -> bool {
    // TODO: Compare the absolute difference to epsilon
    todo!()
}

/// Add 0.1 to itself 10 times and return the result.
///
/// The result will NOT be exactly 1.0 due to floating-point representation.
/// This demonstrates why `==` is dangerous for floats.
fn sum_tenths() -> f64 {
    // TODO: Start with 0.0 and add 0.1 in a loop 10 times
    todo!()
}

/// Return true if `x` is NaN (Not a Number).
///
/// Hint: NaN != NaN, but there's a better way — use the `.is_nan()` method.
fn is_nan(x: f64) -> bool {
    // TODO: Use the is_nan() method
    todo!()
}

/// Divide `a` by `b`, returning None if `b` is zero.
///
/// For non-zero `b`, return Some(a / b).
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    // TODO: Check if b is zero (use == 0.0 here, it's exact for zero).
    // Return None for zero, Some(a / b) otherwise.
    todo!()
}

run_tests! {
    "Float Mysteries",

    "almost_equal: 0.1 + 0.2 is close to 0.3" => {
        assert!(almost_equal(0.1 + 0.2, 0.3, 1e-10));
    },

    "almost_equal: 1.0 and 1.0 are equal within any epsilon" => {
        assert!(almost_equal(1.0, 1.0, 1e-15));
    },

    "almost_equal: 1.0 and 2.0 are NOT close" => {
        assert!(!almost_equal(1.0, 2.0, 0.5));
    },

    "sum_tenths does not equal exactly 1.0" => {
        let result = sum_tenths();
        assert_ne!(result, 1.0, "0.1 added 10 times should NOT be exactly 1.0");
    },

    "sum_tenths is close to 1.0" => {
        let result = sum_tenths();
        assert!(almost_equal(result, 1.0, 1e-10));
    },

    "is_nan detects NaN" => {
        assert!(is_nan(f64::NAN));
    },

    "is_nan: normal numbers are not NaN" => {
        assert!(!is_nan(42.0));
        assert!(!is_nan(0.0));
        assert!(!is_nan(f64::INFINITY));
    },

    "safe_divide: normal division" => {
        assert_eq!(safe_divide(10.0, 2.0), Some(5.0));
    },

    "safe_divide: divide by zero returns None" => {
        assert_eq!(safe_divide(10.0, 0.0), None);
    },

    "safe_divide: zero divided by something is Some(0.0)" => {
        assert_eq!(safe_divide(0.0, 5.0), Some(0.0));
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_almost_equal_close() {
        assert!(almost_equal(0.1 + 0.2, 0.3, 1e-10));
    }

    #[test]
    fn test_almost_equal_exact() {
        assert!(almost_equal(1.0, 1.0, 1e-15));
    }

    #[test]
    fn test_almost_equal_far() {
        assert!(!almost_equal(1.0, 2.0, 0.5));
    }

    #[test]
    fn test_sum_tenths_not_exact() {
        assert_ne!(sum_tenths(), 1.0);
    }

    #[test]
    fn test_sum_tenths_close() {
        assert!((sum_tenths() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_is_nan() {
        assert!(is_nan(f64::NAN));
        assert!(!is_nan(42.0));
        assert!(!is_nan(f64::INFINITY));
    }

    #[test]
    fn test_safe_divide_normal() {
        assert_eq!(safe_divide(10.0, 2.0), Some(5.0));
    }

    #[test]
    fn test_safe_divide_by_zero() {
        assert_eq!(safe_divide(10.0, 0.0), None);
    }

    #[test]
    fn test_safe_divide_zero_numerator() {
        assert_eq!(safe_divide(0.0, 5.0), Some(0.0));
    }
}
