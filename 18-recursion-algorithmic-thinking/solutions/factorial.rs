/// # Factorial Kata -- Solution
///
/// Recursive and iterative factorial implementations.

use kata_harness::run_tests;

/// Compute n! recursively.
fn factorial(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

/// Compute n! iteratively using a loop.
fn factorial_iter(n: u64) -> u64 {
    let mut result = 1u64;
    for i in 1..=n {
        result *= i;
    }
    result
}

run_tests! {
    "Factorial",

    "factorial(0) = 1" => {
        assert_eq!(factorial(0), 1);
    },

    "factorial(1) = 1" => {
        assert_eq!(factorial(1), 1);
    },

    "factorial(5) = 120" => {
        assert_eq!(factorial(5), 120);
    },

    "factorial(10) = 3628800" => {
        assert_eq!(factorial(10), 3_628_800);
    },

    "factorial_iter matches recursive" => {
        for n in 0..=10 {
            assert_eq!(factorial(n), factorial_iter(n), "mismatch at n={}", n);
        }
    },

    "factorial(20) = 2432902008176640000" => {
        assert_eq!(factorial(20), 2_432_902_008_176_640_000);
        assert_eq!(factorial_iter(20), 2_432_902_008_176_640_000);
    },
}
