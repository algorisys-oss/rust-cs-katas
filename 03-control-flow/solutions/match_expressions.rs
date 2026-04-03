//! # Match Expressions — Solution
//!
//! Demonstrates match with ranges, string patterns, and loop + match combos.

use kata_harness::run_tests;

/// Categorize a number into a description.
fn describe_number(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        1..=10 => "small",
        11..=100 => "medium",
        _ => "large",
    }
}

/// Convert a numeric score to a letter grade.
fn grade_score(score: u32) -> char {
    match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        _ => 'F',
    }
}

/// Classify a day name as "weekday", "weekend", or "invalid".
fn day_type(day: &str) -> &'static str {
    match day {
        "Saturday" | "Sunday" => "weekend",
        "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" => "weekday",
        _ => "invalid",
    }
}

/// Count the number of Collatz steps to reach 1.
fn collatz_steps(n: u64) -> u64 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        current = match current % 2 {
            0 => current / 2,
            _ => 3 * current + 1,
        };
        steps += 1;
    }
    steps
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
        assert_eq!(collatz_steps(2), 1);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    },
}
