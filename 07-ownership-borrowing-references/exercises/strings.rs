/// # Strings Kata
///
/// Practice the two string types: owned String and borrowed &str.
/// Master conversions, slicing, and common string operations.
///
/// ## Functions to implement:
/// - `string_from_str(s: &str) -> String` -- convert &str to String
/// - `concatenate(a: &str, b: &str) -> String` -- join two &str into one String
/// - `first_word(s: &str) -> &str` -- return the first word (slice of original)
/// - `word_count(s: &str) -> usize` -- count words separated by whitespace
/// - `replace_spaces(s: &str) -> String` -- replace spaces with underscores
/// - `is_palindrome(s: &str) -> bool` -- check if string reads the same forwards and backwards
///
/// ## Key concepts:
/// - String: owned, heap-allocated, growable -- use when you need to own or modify
/// - &str: borrowed, immutable view -- use for function parameters
/// - String literals ("hello") are &'static str -- baked into the binary
/// - &String auto-derefs to &str, so functions taking &str accept both
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Implement these functions ---

/// Convert a &str to an owned String.
fn string_from_str(_s: &str) -> String {
    // TODO: create an owned String from the borrowed &str
    // Hint: s.to_string(), s.to_owned(), or String::from(s)
    todo!()
}

/// Concatenate two string slices into a new owned String.
fn concatenate(_a: &str, _b: &str) -> String {
    // TODO: join a and b into a single String
    // Hint: format!("{}{}", a, b) or String + &str
    todo!()
}

/// Return the first word in the string (everything before the first space).
/// If there are no spaces, return the entire string.
/// The returned &str borrows from the input -- no allocation needed.
fn first_word(_s: &str) -> &str {
    // TODO: find the index of the first space and return &s[..index]
    // If no space, return the whole string
    // Hint: s.find(' ') returns Option<usize>
    todo!()
}

/// Count the number of whitespace-separated words in the string.
fn word_count(_s: &str) -> usize {
    // TODO: split on whitespace and count non-empty segments
    // Hint: s.split_whitespace().count()
    todo!()
}

/// Replace all spaces with underscores, returning a new String.
fn replace_spaces(_s: &str) -> String {
    // TODO: create a new String with spaces replaced by '_'
    // Hint: s.replace(' ', "_") or iterate chars
    todo!()
}

/// Check if the string is a palindrome (reads the same forwards and backwards).
/// Case-sensitive, ignores nothing (pure character comparison).
fn is_palindrome(_s: &str) -> bool {
    // TODO: compare the string with its reverse
    // Hint: s.chars().rev() gives reversed iterator
    // Compare s.chars() with s.chars().rev() element by element
    todo!()
}

// --- Tests ---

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
