//! # Kata: Debug Detective — Solutions
//!
//! All bugs have been fixed. Each fix is annotated.
//!
//! Run:  cargo run --bin sol-debug-detective -p kata-05-tool-mastery

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
// FIX: Changed `1..n` to `1..=n` so `n` is included in the sum.

fn sum_to_n(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum
}

// ── Function 2 ──────────────────────────────────────────────────────────────
// FIX: Added `.rev()` to reverse the iterator before collecting.

fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
// FIX: Changed `high = mid` to `high = mid - 1`, and guarded against
// underflow when `mid == 0` by checking before the subtraction.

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
            if mid == 0 {
                break;
            }
            high = mid - 1;
        }
    }
    None
}

// ── Function 4 ──────────────────────────────────────────────────────────────
// FIX: Added 'u' to the vowel check and converted each char to lowercase
// so uppercase vowels are also counted.

fn count_vowels(s: &str) -> usize {
    let mut count = 0;
    for c in s.chars() {
        match c.to_ascii_lowercase() {
            'a' | 'e' | 'i' | 'o' | 'u' => count += 1,
            _ => {}
        }
    }
    count
}

// ── Function 5 ──────────────────────────────────────────────────────────────
// FIX: Swapped the base cases: fib(0) = 0, fib(1) = 1 (they were reversed).

fn fibonacci_buggy(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }
    fibonacci_buggy(n - 1) + fibonacci_buggy(n - 2)
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 05c: Debug Detective (Solutions)",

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
