//! # Match Expressions
//!
//! Practice Rust's `match` with ranges, literals, and combining match with loops.
//!
//! ## Functions to implement
//!
//! - `describe_number(n: i32) -> &'static str` — categorize a number:
//!   negative, zero, small (1-10), medium (11-100), large (101+)
//!
//! - `grade_score(score: u32) -> char` — letter grade:
//!   90+ = 'A', 80-89 = 'B', 70-79 = 'C', 60-69 = 'D', below 60 = 'F'
//!
//! - `day_type(day: &str) -> &'static str` — returns "weekday" or "weekend".
//!   Valid days: "Monday" through "Sunday" (case-sensitive).
//!   Returns "invalid" for unrecognized input.
//!
//! - `collatz_steps(n: u64) -> u64` — count the number of steps in the Collatz
//!   sequence to reach 1. Rules: if even, divide by 2; if odd, multiply by 3
//!   and add 1. collatz_steps(1) = 0.
//!
//! ## Hints
//! - Use `match n { ... }` with range patterns like `1..=10`
//! - For negative numbers: `i32::MIN..=-1` or use a guard `n if n < 0`
//! - For day_type, match on string literals: `"Saturday" | "Sunday" => ...`
//! - For collatz: use a `loop` or `while` with match to pick the operation
//!
//! ## Tests: 10

use kata_harness::run_tests;

/// Categorize a number into a description.
fn describe_number(n: i32) -> &'static str {
    // TODO: Use match with range patterns to return:
    //       "negative", "zero", "small", "medium", or "large"
    todo!()
}

/// Convert a numeric score to a letter grade.
fn grade_score(score: u32) -> char {
    // TODO: Use match with range patterns.
    //       90..=100 => 'A', 80..=89 => 'B', etc.
    todo!()
}

/// Classify a day name as "weekday", "weekend", or "invalid".
fn day_type(day: &str) -> &'static str {
    // TODO: Match on day string literals.
    //       "Saturday" | "Sunday" => "weekend"
    //       "Monday" | "Tuesday" | ... => "weekday"
    //       _ => "invalid"
    todo!()
}

/// Count the number of Collatz steps to reach 1.
///
/// Collatz conjecture: start with n.
///   - If even: n = n / 2
///   - If odd:  n = 3n + 1
/// Count how many steps until n becomes 1.
fn collatz_steps(n: u64) -> u64 {
    // TODO: Use a loop. Each iteration, check if n is even or odd
    //       (match n % 2), apply the rule, increment step counter.
    //       Break when n == 1.
    todo!()
}

run_tests! {
    "Match Expressions",

    "describe_number: negative" => {
        assert_eq!(describe_number(-5), "negative");
    },
    "describe_number: zero" => {
        assert_eq!(describe_number(0), "zero");
    },
    "describe_number: small (1-10)" => {
        assert_eq!(describe_number(7), "small");
        assert_eq!(describe_number(10), "small");
    },
    "describe_number: medium (11-100)" => {
        assert_eq!(describe_number(50), "medium");
        assert_eq!(describe_number(100), "medium");
    },
    "describe_number: large (101+)" => {
        assert_eq!(describe_number(101), "large");
        assert_eq!(describe_number(1000), "large");
    },
    "grade_score: A for 90+" => {
        assert_eq!(grade_score(95), 'A');
        assert_eq!(grade_score(90), 'A');
    },
    "grade_score: B, C, D, F" => {
        assert_eq!(grade_score(85), 'B');
        assert_eq!(grade_score(72), 'C');
        assert_eq!(grade_score(65), 'D');
        assert_eq!(grade_score(50), 'F');
    },
    "day_type: weekday and weekend" => {
        assert_eq!(day_type("Monday"), "weekday");
        assert_eq!(day_type("Saturday"), "weekend");
        assert_eq!(day_type("Sunday"), "weekend");
        assert_eq!(day_type("blah"), "invalid");
    },
    "collatz_steps: 1 takes 0 steps" => {
        assert_eq!(collatz_steps(1), 0);
    },
    "collatz_steps: known sequences" => {
        assert_eq!(collatz_steps(2), 1);    // 2 -> 1
        assert_eq!(collatz_steps(6), 8);    // 6->3->10->5->16->8->4->2->1
        assert_eq!(collatz_steps(27), 111);
    },
}
