/// # Recursive Strings Kata
///
/// Practice recursion with string and number manipulation. Every function
/// must be implemented recursively (no loops!).
///
/// ## Functions to implement:
/// - `fn reverse(s: &str) -> String` -- reverse a string recursively
/// - `fn is_palindrome(s: &str) -> bool` -- check if string is a palindrome
/// - `fn sum_digits(n: u32) -> u32` -- sum all digits of a number
///
/// ## Hints:
/// - reverse: base case is empty/single char. Take first char, reverse the rest, append first at end.
/// - is_palindrome: base case is len <= 1. Compare first and last chars, recurse on middle.
/// - sum_digits: base case is n < 10. Otherwise n % 10 + sum_digits(n / 10).
///
/// ## Tests: 8

use kata_harness::run_tests;

/// Reverse a string recursively. No loops allowed!
fn reverse(_s: &str) -> String {
    // TODO: base case for empty/single char
    // TODO: take last char + reverse of everything except last
    todo!()
}

/// Check if a string is a palindrome (reads the same forwards and backwards).
/// Recursive implementation -- no loops!
fn is_palindrome(_s: &str) -> bool {
    // TODO: base case for len <= 1
    // TODO: compare first and last chars, recurse on the middle slice
    todo!()
}

/// Sum all digits of a non-negative integer. Recursive -- no loops!
/// Example: sum_digits(1234) = 1 + 2 + 3 + 4 = 10
fn sum_digits(_n: u32) -> u32 {
    // TODO: base case when n < 10
    // TODO: n % 10 + sum_digits(n / 10)
    todo!()
}

run_tests! {
    "Recursive Strings",

    "reverse empty and single char" => {
        assert_eq!(reverse(""), "");
        assert_eq!(reverse("a"), "a");
    },

    "reverse words" => {
        assert_eq!(reverse("hello"), "olleh");
        assert_eq!(reverse("rust"), "tsur");
        assert_eq!(reverse("abcdef"), "fedcba");
    },

    "is_palindrome: true cases" => {
        assert!(is_palindrome(""));
        assert!(is_palindrome("a"));
        assert!(is_palindrome("aba"));
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("abba"));
    },

    "is_palindrome: false cases" => {
        assert!(!is_palindrome("hello"));
        assert!(!is_palindrome("ab"));
        assert!(!is_palindrome("rust"));
    },

    "sum_digits: single digit" => {
        assert_eq!(sum_digits(0), 0);
        assert_eq!(sum_digits(5), 5);
        assert_eq!(sum_digits(9), 9);
    },

    "sum_digits: multiple digits" => {
        assert_eq!(sum_digits(12), 3);
        assert_eq!(sum_digits(1234), 10);
        assert_eq!(sum_digits(999), 27);
    },

    "sum_digits: large number" => {
        assert_eq!(sum_digits(123456789), 45);
    },

    "reverse is its own inverse" => {
        let s = "recursion";
        assert_eq!(reverse(&reverse(s)), s);
    },
}
