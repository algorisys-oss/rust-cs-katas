/// # Power (Exponentiation) Kata -- Solution
///
/// Fast exponentiation by squaring in O(log n).

use kata_harness::run_tests;

/// Compute base raised to the power exp using exponentiation by squaring.
fn power(base: f64, exp: i32) -> f64 {
    if exp == 0 {
        1.0
    } else if exp < 0 {
        1.0 / power(base, -exp)
    } else if exp % 2 == 0 {
        power(base * base, exp / 2)
    } else {
        base * power(base, exp - 1)
    }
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
