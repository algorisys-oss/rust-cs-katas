//! # Kata: Debug Detective
//!
//! Each function below has a bug. Your job is to find and fix it.
//! Use the failing tests and the bug hints to guide you.
//!
//! Debugging strategies:
//! - Read the test expectations carefully
//! - Add println!() to trace values (run with `-- --nocapture`)
//! - Use rust-gdb to step through the logic
//! - Think about edge cases and off-by-one errors
//!
//! Functions to fix:
//! - sum_to_n: sum of 1..=n (off-by-one)
//! - reverse_string: reverse a string (logic error)
//! - binary_search: find target in sorted array (boundary error)
//! - count_vowels: count vowels in a string (missing vowels)
//! - fibonacci_buggy: compute nth fibonacci number (wrong base case)
//!
//! Run:  cargo run --bin ex-debug-detective -p kata-05-tool-mastery
//! Tests: 12

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
/// Return the sum 1 + 2 + ... + n.
///
/// BUG HINT: The loop bound is wrong by one.
// TODO: Fix the off-by-one error.

fn sum_to_n(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..n {  // BUG: should this be 1..n or 1..=n?
        sum += i;
    }
    sum
}

// ── Function 2 ──────────────────────────────────────────────────────────────
/// Reverse the characters of a string.
///
/// BUG HINT: The characters are collected but not actually reversed.
// TODO: Fix so the string is truly reversed.

fn reverse_string(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    // BUG: forgot to reverse!
    chars.into_iter().collect()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
/// Binary search for `target` in a sorted slice. Return its index or None.
///
/// BUG HINT: The midpoint calculation or boundary update has an error.
// TODO: Fix the boundary error in the search.

fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }
    let mut low: usize = 0;
    let mut high: usize = arr.len() - 1;

    while low <= high {
        let mid = (low + high) / 2;
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
            low = mid + 1;
        } else {
            // BUG: what happens when mid is 0?
            high = mid;  // Should be mid - 1, but also must handle underflow
        }
    }
    None
}

// ── Function 4 ──────────────────────────────────────────────────────────────
/// Count the number of vowels (a, e, i, o, u) in a string.
/// Should be case-insensitive.
///
/// BUG HINT: Not all vowels are being checked, and case is not handled.
// TODO: Fix the vowel list and handle uppercase.

fn count_vowels(s: &str) -> usize {
    let mut count = 0;
    for c in s.chars() {
        // BUG: missing 'u' and not handling uppercase
        if c == 'a' || c == 'e' || c == 'i' || c == 'o' {
            count += 1;
        }
    }
    count
}

// ── Function 5 ──────────────────────────────────────────────────────────────
/// Return the nth Fibonacci number (0-indexed).
/// fib(0) = 0, fib(1) = 1, fib(2) = 1, fib(3) = 2, ...
///
/// BUG HINT: The base cases are wrong.
// TODO: Fix the base cases.

fn fibonacci_buggy(n: u32) -> u64 {
    // BUG: base cases are swapped
    if n == 0 {
        return 1;
    }
    if n == 1 {
        return 0;
    }
    fibonacci_buggy(n - 1) + fibonacci_buggy(n - 2)
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 05c: Debug Detective",

    "sum_to_n(1) == 1" => {
        assert_eq!(sum_to_n(1), 1);
    },
    "sum_to_n(5) == 15" => {
        assert_eq!(sum_to_n(5), 15);
    },
    "sum_to_n(100) == 5050" => {
        assert_eq!(sum_to_n(100), 5050);
    },
    "reverse_string(\"hello\") == \"olleh\"" => {
        assert_eq!(reverse_string("hello"), "olleh");
    },
    "reverse_string(\"\") == \"\"" => {
        assert_eq!(reverse_string(""), "");
    },
    "binary_search finds first element" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 1), Some(0));
    },
    "binary_search finds last element" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 9), Some(4));
    },
    "binary_search returns None for missing" => {
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 4), None);
    },
    "count_vowels(\"hello\") == 2" => {
        assert_eq!(count_vowels("hello"), 2);
    },
    "count_vowels(\"AEIOU\") == 5 (case insensitive)" => {
        assert_eq!(count_vowels("AEIOU"), 5);
    },
    "fibonacci_buggy(0) == 0" => {
        assert_eq!(fibonacci_buggy(0), 0);
    },
    "fibonacci_buggy(10) == 55" => {
        assert_eq!(fibonacci_buggy(10), 55);
    },
}
