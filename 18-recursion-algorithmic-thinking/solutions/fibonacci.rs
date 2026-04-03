/// # Fibonacci Kata -- Solution
///
/// Three implementations demonstrating the performance impact of algorithm choice.

use kata_harness::run_tests;
use std::collections::HashMap;

/// Naive recursive Fibonacci. O(2^n) -- very slow for large n!
fn fib_recursive(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib_recursive(n - 1) + fib_recursive(n - 2),
    }
}

/// Iterative Fibonacci. O(n) time, O(1) space.
fn fib_iterative(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut prev = 0u64;
    let mut curr = 1u64;
    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    curr
}

/// Memoized recursive Fibonacci. O(n) time, O(n) space.
fn fib_memoized(n: u32) -> u64 {
    fn helper(n: u32, cache: &mut HashMap<u32, u64>) -> u64 {
        if let Some(&result) = cache.get(&n) {
            return result;
        }
        let result = match n {
            0 => 0,
            1 => 1,
            _ => helper(n - 1, cache) + helper(n - 2, cache),
        };
        cache.insert(n, result);
        result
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
