//! # Kata: Error Handling
//!
//! Implement proper error handling using Result and Option.
//! Each function has a clear contract — return meaningful errors
//! instead of panicking.
//!
//! Functions to implement:
//! - parse_and_double: parse a string to i32, double it
//! - safe_divide: divide two floats, handle division by zero
//! - find_first_even: find the first even number in a slice
//! - chain_operations: parse, validate range, convert to word
//!
//! Run:  cargo run --bin ex-error-handling -p kata-05-tool-mastery
//! Tests: 10

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
/// Parse the string `s` as an i32, then double it.
/// Return an error message if parsing fails.
///
/// Examples:
///   parse_and_double("5")     => Ok(10)
///   parse_and_double("hello") => Err("Failed to parse 'hello' as an integer")
///
// TODO: Parse `s` with .parse::<i32>(), double the result,
//       and return a descriptive error on failure.

fn parse_and_double(s: &str) -> Result<i32, String> {
    todo!()
}

// ── Function 2 ──────────────────────────────────────────────────────────────
/// Divide `a` by `b`. Return an error if `b` is zero.
///
/// Examples:
///   safe_divide(10.0, 2.0) => Ok(5.0)
///   safe_divide(1.0, 0.0)  => Err("Cannot divide by zero")
///
// TODO: Check if `b` is zero (use `b == 0.0`), return error or Ok(a / b).

fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    todo!()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
/// Return the first even number in the slice, or None if there are no evens.
///
/// Examples:
///   find_first_even(&[1, 3, 4, 6]) => Some(4)
///   find_first_even(&[1, 3, 5])    => None
///
// TODO: Iterate over `numbers` and return the first even one.

fn find_first_even(numbers: &[i32]) -> Option<i32> {
    todo!()
}

// ── Function 4 ──────────────────────────────────────────────────────────────
/// Chain multiple fallible operations:
/// 1. Parse `input` as a u32
/// 2. Validate it is in the range 1..=100
/// 3. Return a category string:
///      1..=25   => "low"
///      26..=50  => "medium"
///      51..=75  => "high"
///      76..=100 => "very high"
///
/// Return descriptive errors for parse failure or out-of-range.
///
/// Examples:
///   chain_operations("10")  => Ok("low".to_string())
///   chain_operations("abc") => Err("Failed to parse 'abc' as a number")
///   chain_operations("0")   => Err("0 is out of range (must be 1-100)")
///
// TODO: Implement the three steps above, returning errors at each stage.

fn chain_operations(input: &str) -> Result<String, String> {
    todo!()
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 05b: Error Handling",

    "parse_and_double(\"5\") == Ok(10)" => {
        assert_eq!(parse_and_double("5"), Ok(10));
    },
    "parse_and_double(\"-3\") == Ok(-6)" => {
        assert_eq!(parse_and_double("-3"), Ok(-6));
    },
    "parse_and_double(\"hello\") is Err" => {
        assert!(parse_and_double("hello").is_err());
    },
    "safe_divide(10.0, 2.0) == Ok(5.0)" => {
        assert_eq!(safe_divide(10.0, 2.0), Ok(5.0));
    },
    "safe_divide(1.0, 0.0) is Err" => {
        assert!(safe_divide(1.0, 0.0).is_err());
    },
    "find_first_even(&[1, 3, 4, 6]) == Some(4)" => {
        assert_eq!(find_first_even(&[1, 3, 4, 6]), Some(4));
    },
    "find_first_even(&[1, 3, 5]) == None" => {
        assert_eq!(find_first_even(&[1, 3, 5]), None);
    },
    "chain_operations(\"10\") == Ok(\"low\")" => {
        assert_eq!(chain_operations("10"), Ok("low".to_string()));
    },
    "chain_operations(\"50\") == Ok(\"medium\")" => {
        assert_eq!(chain_operations("50"), Ok("medium".to_string()));
    },
    "chain_operations(\"999\") is Err (out of range)" => {
        assert!(chain_operations("999").is_err());
    },
}
