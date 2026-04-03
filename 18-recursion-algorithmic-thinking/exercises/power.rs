/// # Power (Exponentiation) Kata
///
/// Implement fast exponentiation using the "exponentiation by squaring"
/// technique. This is a classic divide-and-conquer algorithm that computes
/// base^exp in O(log n) time instead of O(n).
///
/// ## Functions to implement:
/// - `fn power(base: f64, exp: i32) -> f64`
///
/// ## Algorithm:
/// - If exp == 0, return 1.0
/// - If exp < 0, return 1.0 / power(base, -exp)
/// - If exp is even: power(base, exp) = power(base * base, exp / 2)
/// - If exp is odd: power(base, exp) = base * power(base, exp - 1)
///
/// ## Hints:
/// - Handle negative exponents by inverting the result
/// - Use exp % 2 == 0 to check even/odd
/// - The key insight: base^8 = (base^2)^4 = ((base^2)^2)^2 -- only 3 multiplications!
///
/// ## Tests: 6

use kata_harness::run_tests;

/// Compute base raised to the power exp using exponentiation by squaring.
/// Handles negative exponents. O(log |exp|) multiplications.
fn power(_base: f64, _exp: i32) -> f64 {
    // TODO: handle exp == 0, negative exp, even exp, odd exp
    todo!()
}

run_tests! {
    "Power",

    "anything to the power 0 is 1" => {
        assert!((power(5.0, 0) - 1.0).abs() < f64::EPSILON);
        assert!((power(0.0, 0) - 1.0).abs() < f64::EPSILON);
    },

    "base to the power 1 is base" => {
        assert!((power(7.0, 1) - 7.0).abs() < f64::EPSILON);
        assert!((power(3.14, 1) - 3.14).abs() < f64::EPSILON);
    },

    "2^10 = 1024" => {
        assert!((power(2.0, 10) - 1024.0).abs() < f64::EPSILON);
    },

    "3^5 = 243" => {
        assert!((power(3.0, 5) - 243.0).abs() < f64::EPSILON);
    },

    "negative exponents" => {
        assert!((power(2.0, -1) - 0.5).abs() < 1e-10);
        assert!((power(2.0, -3) - 0.125).abs() < 1e-10);
        assert!((power(5.0, -2) - 0.04).abs() < 1e-10);
    },

    "large exponent (fast thanks to squaring)" => {
        assert!((power(2.0, 30) - 1_073_741_824.0).abs() < 1.0);
        assert!((power(1.001, 1000) - 1.001_f64.powi(1000)).abs() < 1e-6);
    },
}
