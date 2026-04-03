// ============================================================================
// Kata 01 — About Me
// ============================================================================
//
// Build small functions that return strings and vectors. This exercises
// basic let bindings, format!, if/else, String manipulation, and Vec.
//
// Functions to implement:
//   - about_me()                  -> multi-line string about yourself
//   - favorite_numbers()          -> Vec<u32> with exactly 3 numbers
//   - describe_number(n)          -> "positive", "negative", or "zero"
//   - repeat_message(msg, times)  -> msg repeated `times` times, newline-separated
//
// Tests: 10
// Difficulty: Beginner
// ============================================================================

use kata_harness::run_tests;

/// Returns a multi-line string about yourself.
///
/// The string must contain at least 3 lines (separated by '\n') and must
/// not be empty. Fill in your own details!
///
/// Example:
///   "Name: Ada Lovelace\nAge: 17\nLanguage: Rust"
fn about_me() -> String {
    todo!("Return a multi-line string with at least 3 lines about yourself")
}

/// Returns a Vec containing exactly 3 of your favorite numbers.
///
/// Example: vec![7, 42, 256]
fn favorite_numbers() -> Vec<u32> {
    todo!("Return a Vec<u32> with exactly 3 numbers")
}

/// Describes whether a number is positive, negative, or zero.
///
/// Returns:
///   - "positive" if n > 0
///   - "negative" if n < 0
///   - "zero"     if n == 0
fn describe_number(n: i32) -> String {
    todo!("Use if/else to classify the number")
}

/// Returns `msg` repeated `times` times, each on its own line.
///
/// The lines are separated by '\n'. There is NO trailing newline.
///
/// Examples:
///   repeat_message("hi", 3) -> "hi\nhi\nhi"
///   repeat_message("ok", 1) -> "ok"
///   repeat_message("x", 0)  -> ""
fn repeat_message(msg: &str, times: usize) -> String {
    todo!("Build a string with msg repeated times times, separated by newlines")
}

// ============================================================================
// Test harness (visual output when run with `cargo run --bin ex-about-me`)
// ============================================================================

run_tests! {
    "Kata 01: About Me",

    "about_me is not empty" => {
        let info = about_me();
        assert!(!info.is_empty(), "about_me() should not return an empty string");
    },

    "about_me has at least 3 lines" => {
        let info = about_me();
        let line_count = info.lines().count();
        assert!(line_count >= 3, "Expected at least 3 lines, got {}", line_count);
    },

    "favorite_numbers returns exactly 3 numbers" => {
        let nums = favorite_numbers();
        assert_eq!(nums.len(), 3, "Expected 3 numbers, got {}", nums.len());
    },

    "favorite_numbers are all positive" => {
        let nums = favorite_numbers();
        assert!(nums.iter().all(|&n| n > 0), "All favorite numbers should be > 0");
    },

    "describe_number: positive" => {
        assert_eq!(describe_number(42), "positive");
    },

    "describe_number: negative" => {
        assert_eq!(describe_number(-7), "negative");
    },

    "describe_number: zero" => {
        assert_eq!(describe_number(0), "zero");
    },

    "repeat_message: 3 times" => {
        assert_eq!(repeat_message("hi", 3), "hi\nhi\nhi");
    },

    "repeat_message: 1 time" => {
        assert_eq!(repeat_message("ok", 1), "ok");
    },

    "repeat_message: 0 times" => {
        assert_eq!(repeat_message("x", 0), "");
    },
}

// ============================================================================
// Standard tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_about_me_not_empty() {
        assert!(!about_me().is_empty());
    }

    #[test]
    fn test_about_me_has_lines() {
        assert!(about_me().lines().count() >= 3);
    }

    #[test]
    fn test_favorite_numbers_count() {
        assert_eq!(favorite_numbers().len(), 3);
    }

    #[test]
    fn test_favorite_numbers_positive() {
        assert!(favorite_numbers().iter().all(|&n| n > 0));
    }

    #[test]
    fn test_describe_positive() {
        assert_eq!(describe_number(1), "positive");
        assert_eq!(describe_number(100), "positive");
    }

    #[test]
    fn test_describe_negative() {
        assert_eq!(describe_number(-1), "negative");
        assert_eq!(describe_number(-999), "negative");
    }

    #[test]
    fn test_describe_zero() {
        assert_eq!(describe_number(0), "zero");
    }

    #[test]
    fn test_repeat_three() {
        assert_eq!(repeat_message("hi", 3), "hi\nhi\nhi");
    }

    #[test]
    fn test_repeat_one() {
        assert_eq!(repeat_message("ok", 1), "ok");
    }

    #[test]
    fn test_repeat_zero() {
        assert_eq!(repeat_message("x", 0), "");
    }
}
