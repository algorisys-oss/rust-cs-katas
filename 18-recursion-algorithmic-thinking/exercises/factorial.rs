/// # Factorial Kata
///
/// Implement factorial both recursively and iteratively. Compare how each
/// version uses the call stack differently.
///
/// ## Functions to implement:
/// - `fn factorial(n: u64) -> u64` -- recursive implementation
/// - `fn factorial_iter(n: u64) -> u64` -- iterative implementation
///
/// ## Hints:
/// - Base case: factorial(0) = 1
/// - Recursive case: factorial(n) = n * factorial(n - 1)
/// - Iterative: use a loop accumulating the product
///
/// ## Tests: 6

use kata_harness::run_tests;

/// Compute n! recursively.
/// factorial(0) = 1, factorial(n) = n * factorial(n - 1)
fn factorial(_n: u64) -> u64 {
    // TODO: base case when n == 0, otherwise n * factorial(n - 1)
    todo!()
}

/// Compute n! iteratively using a loop.
fn factorial_iter(_n: u64) -> u64 {
    // TODO: loop from 1 to n, accumulating the product
    todo!()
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
