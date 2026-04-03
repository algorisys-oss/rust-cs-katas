//! # Kata: Error Handling — Solutions
//!
//! Proper error handling using Result and Option.
//!
//! Run:  cargo run --bin sol-error-handling -p kata-05-tool-mastery

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────

fn parse_and_double(s: &str) -> Result<i32, String> {
    let n = s
        .parse::<i32>()
        .map_err(|_| format!("Failed to parse '{}' as an integer", s))?;
    Ok(n * 2)
}

// ── Function 2 ──────────────────────────────────────────────────────────────

fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// ── Function 3 ──────────────────────────────────────────────────────────────

fn find_first_even(numbers: &[i32]) -> Option<i32> {
    numbers.iter().find(|&&x| x % 2 == 0).copied()
}

// ── Function 4 ──────────────────────────────────────────────────────────────

fn chain_operations(input: &str) -> Result<String, String> {
    let n = input
        .parse::<u32>()
        .map_err(|_| format!("Failed to parse '{}' as a number", input))?;

    if !(1..=100).contains(&n) {
        return Err(format!("{} is out of range (must be 1-100)", n));
    }

    let category = match n {
        1..=25 => "low",
        26..=50 => "medium",
        51..=75 => "high",
        76..=100 => "very high",
        _ => unreachable!(),
    };

    Ok(category.to_string())
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 05b: Error Handling (Solutions)",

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
