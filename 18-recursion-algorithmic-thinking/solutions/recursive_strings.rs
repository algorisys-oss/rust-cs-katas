/// # Recursive Strings Kata -- Solution
///
/// String and number recursion without loops.

use kata_harness::run_tests;

/// Reverse a string recursively.
fn reverse(s: &str) -> String {
    if s.len() <= 1 {
        return s.to_string();
    }
    // Take the last character and prepend it to the reverse of the rest
    let last = &s[s.len() - 1..];
    let rest = &s[..s.len() - 1];
    format!("{}{}", last, reverse(rest))
}

/// Check if a string is a palindrome recursively.
fn is_palindrome(s: &str) -> bool {
    if s.len() <= 1 {
        return true;
    }
    let bytes = s.as_bytes();
    if bytes[0] != bytes[s.len() - 1] {
        return false;
    }
    is_palindrome(&s[1..s.len() - 1])
}

/// Sum all digits of a non-negative integer recursively.
fn sum_digits(n: u32) -> u32 {
    if n < 10 {
        n
    } else {
        n % 10 + sum_digits(n / 10)
    }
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
