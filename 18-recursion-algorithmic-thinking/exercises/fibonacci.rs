/// # Fibonacci Kata
///
/// Implement Fibonacci three ways: naive recursive (slow!), iterative (fast),
/// and memoized recursive (fast). Compare their performance characteristics.
///
/// ## Functions to implement:
/// - `fn fib_recursive(n: u32) -> u64` -- naive O(2^n) recursive
/// - `fn fib_iterative(n: u32) -> u64` -- O(n) iterative
/// - `fn fib_memoized(n: u32) -> u64` -- O(n) memoized recursive
///
/// ## Hints:
/// - Base cases: fib(0) = 0, fib(1) = 1
/// - Recursive: fib(n) = fib(n-1) + fib(n-2)
/// - Iterative: track two variables (prev, curr), update in a loop
/// - Memoized: use a HashMap<u32, u64> to cache computed values
///
/// ## Tests: 8

use kata_harness::run_tests;
use std::collections::HashMap;

/// Naive recursive Fibonacci. O(2^n) -- very slow for large n!
fn fib_recursive(_n: u32) -> u64 {
    // TODO: base cases for 0 and 1, then fib(n-1) + fib(n-2)
    todo!()
}

/// Iterative Fibonacci. O(n) time, O(1) space.
fn fib_iterative(_n: u32) -> u64 {
    // TODO: use two variables to track the previous two values
    todo!()
}

/// Memoized recursive Fibonacci. O(n) time, O(n) space.
/// Uses a HashMap to cache previously computed results.
fn fib_memoized(n: u32) -> u64 {
    fn helper(_n: u32, _cache: &mut HashMap<u32, u64>) -> u64 {
        // TODO: check cache first, then compute and store result
        todo!()
    }
    let mut cache = HashMap::new();
    helper(n, &mut cache)
}

run_tests! {
    "Fibonacci",

    "fib_recursive base cases" => {
        assert_eq!(fib_recursive(0), 0);
        assert_eq!(fib_recursive(1), 1);
    },

    "fib_recursive small values" => {
        assert_eq!(fib_recursive(2), 1);
        assert_eq!(fib_recursive(3), 2);
        assert_eq!(fib_recursive(4), 3);
        assert_eq!(fib_recursive(5), 5);
    },

    "fib_recursive(10) = 55" => {
        assert_eq!(fib_recursive(10), 55);
    },

    "fib_iterative base cases" => {
        assert_eq!(fib_iterative(0), 0);
        assert_eq!(fib_iterative(1), 1);
    },

    "fib_iterative matches recursive for small n" => {
        for n in 0..=20 {
            assert_eq!(fib_iterative(n), fib_recursive(n), "mismatch at n={}", n);
        }
    },

    "fib_iterative handles large n" => {
        assert_eq!(fib_iterative(50), 12_586_269_025);
    },

    "fib_memoized matches iterative" => {
        for n in 0..=30 {
            assert_eq!(fib_memoized(n), fib_iterative(n), "mismatch at n={}", n);
        }
    },

    "fib_memoized handles large n" => {
        assert_eq!(fib_memoized(50), 12_586_269_025);
        assert_eq!(fib_memoized(70), 190_392_490_709_135);
    },
}
