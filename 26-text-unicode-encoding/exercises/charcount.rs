/// # Character Counting Kata
///
/// Classify and count characters in strings. Work with Rust's char type
/// and its Unicode-aware classification methods.
///
/// ## Functions to implement:
/// - `fn count_chars_by_type(s: &str) -> (usize, usize, usize, usize)`
///   Returns (letters, digits, whitespace, other)
/// - `fn most_frequent_char(s: &str) -> Option<char>`
///   Returns the character that appears most often (first one wins ties)
///
/// ## Hints:
/// - Use char::is_alphabetic(), char::is_ascii_digit(), char::is_whitespace()
/// - For most_frequent_char, use a HashMap to count occurrences
///
/// ## Tests: 8

use kata_harness::run_tests;
use std::collections::HashMap;

/// Count characters by type: (letters, digits, whitespace, other).
fn count_chars_by_type(_s: &str) -> (usize, usize, usize, usize) {
    // TODO: iterate over chars, classify each one, count each category
    todo!()
}

/// Return the most frequently occurring character, or None for empty strings.
/// If there's a tie, return the character that appears first in the string.
fn most_frequent_char(_s: &str) -> Option<char> {
    // TODO: count occurrences with a HashMap, find the max
    // To break ties by first occurrence, track order of first appearance
    todo!()
}

// --- Tests ---

run_tests! {
    "Character Counting",

    "count empty string" => {
        assert_eq!(count_chars_by_type(""), (0, 0, 0, 0));
    },

    "count pure letters" => {
        assert_eq!(count_chars_by_type("hello"), (5, 0, 0, 0));
    },

    "count mixed ASCII" => {
        let (letters, digits, whitespace, other) = count_chars_by_type("Hello, World! 123");
        assert_eq!(letters, 10);
        assert_eq!(digits, 3);
        assert_eq!(whitespace, 2);
        assert_eq!(other, 2); // comma and exclamation
    },

    "count with unicode letters" => {
        let (letters, digits, whitespace, other) = count_chars_by_type("\u{00E9}\u{00E8}\u{00EA}");
        assert_eq!(letters, 3);
        assert_eq!(digits, 0);
        assert_eq!(whitespace, 0);
        assert_eq!(other, 0);
    },

    "count digits and symbols" => {
        let (letters, digits, whitespace, other) = count_chars_by_type("3.14 + 2.71");
        assert_eq!(letters, 0);
        assert_eq!(digits, 6);
        assert_eq!(whitespace, 2);
        assert_eq!(other, 3); // two dots and a plus
    },

    "most frequent char simple" => {
        assert_eq!(most_frequent_char("aabbbcc"), Some('b'));
    },

    "most frequent char empty" => {
        assert_eq!(most_frequent_char(""), None);
    },

    "most frequent char tie goes to first" => {
        // 'a' and 'b' both appear twice, 'a' appears first
        assert_eq!(most_frequent_char("abab"), Some('a'));
    },
}
