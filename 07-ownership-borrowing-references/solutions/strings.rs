/// # Strings Kata -- Solution
///
/// Demonstrates String vs &str: owned vs borrowed string types.

use kata_harness::run_tests;

/// Convert a &str to an owned String.
fn string_from_str(s: &str) -> String {
    s.to_owned()
}

/// Concatenate two string slices into a new owned String.
fn concatenate(a: &str, b: &str) -> String {
    format!("{}{}", a, b)
}

/// Return the first word in the string (everything before the first space).
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(idx) => &s[..idx],
        None => s,
    }
}

/// Count the number of whitespace-separated words in the string.
fn word_count(s: &str) -> usize {
    s.split_whitespace().count()
}

/// Replace all spaces with underscores, returning a new String.
fn replace_spaces(s: &str) -> String {
    s.replace(' ', "_")
}

/// Check if the string is a palindrome.
fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let reversed: Vec<char> = s.chars().rev().collect();
    chars == reversed
}

run_tests! {
    "Strings",

    "string_from_str: converts &str to String" => {
        let borrowed: &str = "hello";
        let owned: String = string_from_str(borrowed);
        assert_eq!(owned, "hello");
    },

    "string_from_str: empty string" => {
        assert_eq!(string_from_str(""), "");
    },

    "concatenate: joins two strings" => {
        assert_eq!(concatenate("hello", " world"), "hello world");
    },

    "concatenate: works with empty strings" => {
        assert_eq!(concatenate("", "rust"), "rust");
        assert_eq!(concatenate("rust", ""), "rust");
    },

    "first_word: returns first word" => {
        assert_eq!(first_word("hello world"), "hello");
    },

    "first_word: single word returns entire string" => {
        assert_eq!(first_word("rust"), "rust");
    },

    "first_word: empty string returns empty" => {
        assert_eq!(first_word(""), "");
    },

    "word_count: counts words" => {
        assert_eq!(word_count("the quick brown fox"), 4);
    },

    "word_count: handles extra whitespace" => {
        assert_eq!(word_count("  hello   world  "), 2);
    },

    "replace_spaces: replaces spaces with underscores" => {
        assert_eq!(replace_spaces("hello world"), "hello_world");
    },

    "is_palindrome: detects palindromes" => {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("aba"));
        assert!(is_palindrome("a"));
        assert!(is_palindrome(""));
    },

    "is_palindrome: rejects non-palindromes" => {
        assert!(!is_palindrome("hello"));
        assert!(!is_palindrome("ab"));
    },
}
