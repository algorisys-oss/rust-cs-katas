/// # Borrowing Kata -- Solution
///
/// Demonstrates shared references (&T) and mutable references (&mut T).

use kata_harness::run_tests;

/// Return the length of the borrowed string slice.
fn string_length(s: &str) -> usize {
    s.len()
}

/// Return the first character of the string, or None if empty.
fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}

/// Append " world" to the string via a mutable reference.
fn push_greeting(s: &mut String) {
    s.push_str(" world");
}

/// Swap the contents of two mutable String references.
fn swap_strings(a: &mut String, b: &mut String) {
    std::mem::swap(a, b);
}

/// Count how many times character `c` appears in string `s`.
fn count_char(s: &str, c: char) -> usize {
    s.chars().filter(|&ch| ch == c).count()
}

/// If the string is longer than max_len bytes, truncate it to max_len.
fn truncate_to(s: &mut String, max_len: usize) {
    if s.len() > max_len {
        s.truncate(max_len);
    }
}

run_tests! {
    "Borrowing",

    "string_length: basic string" => {
        let s = String::from("hello");
        assert_eq!(string_length(&s), 5);
        assert_eq!(s, "hello");
    },

    "string_length: empty string" => {
        assert_eq!(string_length(""), 0);
    },

    "first_char: returns Some for non-empty" => {
        assert_eq!(first_char("rust"), Some('r'));
    },

    "first_char: returns None for empty" => {
        assert_eq!(first_char(""), None);
    },

    "push_greeting: appends to string" => {
        let mut s = String::from("hello");
        push_greeting(&mut s);
        assert_eq!(s, "hello world");
    },

    "push_greeting: works on empty string" => {
        let mut s = String::new();
        push_greeting(&mut s);
        assert_eq!(s, " world");
    },

    "swap_strings: swaps contents" => {
        let mut a = String::from("alpha");
        let mut b = String::from("beta");
        swap_strings(&mut a, &mut b);
        assert_eq!(a, "beta");
        assert_eq!(b, "alpha");
    },

    "swap_strings: works with empty and non-empty" => {
        let mut a = String::new();
        let mut b = String::from("data");
        swap_strings(&mut a, &mut b);
        assert_eq!(a, "data");
        assert_eq!(b, "");
    },

    "count_char: counts occurrences" => {
        assert_eq!(count_char("mississippi", 's'), 4);
    },

    "count_char: returns 0 when not found" => {
        assert_eq!(count_char("hello", 'z'), 0);
    },

    "truncate_to: truncates long strings" => {
        let mut s = String::from("hello world");
        truncate_to(&mut s, 5);
        assert_eq!(s, "hello");
    },

    "truncate_to: leaves short strings unchanged" => {
        let mut s = String::from("hi");
        truncate_to(&mut s, 10);
        assert_eq!(s, "hi");
    },
}
