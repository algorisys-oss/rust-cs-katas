/// # Borrowing Kata
///
/// Practice shared references (&T) and mutable references (&mut T).
/// The borrow checker enforces: many &T OR one &mut T, never both.
///
/// ## Functions to implement:
/// - `string_length(s: &str) -> usize` -- borrow to read length
/// - `first_char(s: &str) -> Option<char>` -- borrow to read first char
/// - `push_greeting(s: &mut String)` -- mutably borrow to append " world"
/// - `swap_strings(a: &mut String, b: &mut String)` -- swap two &mut Strings
/// - `count_char(s: &str, c: char) -> usize` -- count char occurrences
/// - `truncate_to(s: &mut String, max_len: usize)` -- truncate if too long
///
/// ## Key concepts:
/// - &T: shared (immutable) reference -- can have many at once
/// - &mut T: exclusive (mutable) reference -- can have only one
/// - References do not own the data -- the original owner is unaffected
/// - The borrow checker prevents data races at compile time
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Implement these functions ---

/// Return the length of the borrowed string slice.
/// This demonstrates the simplest form of borrowing: read-only access.
fn string_length(_s: &str) -> usize {
    // TODO: return the length of s
    todo!()
}

/// Return the first character of the string, or None if empty.
fn first_char(_s: &str) -> Option<char> {
    // TODO: use .chars().next() to get the first character
    todo!()
}

/// Append " world" to the string via a mutable reference.
/// The caller retains ownership; we just modify in place.
fn push_greeting(_s: &mut String) {
    // TODO: push_str(" world") onto s
    todo!()
}

/// Swap the contents of two mutable String references.
/// After calling swap_strings(&mut a, &mut b), a has b's old value and vice versa.
fn swap_strings(_a: &mut String, _b: &mut String) {
    // TODO: swap the contents of a and b
    // Hint: std::mem::swap or use a temporary variable with clone
    // Best approach: std::mem::swap(a, b)
    todo!()
}

/// Count how many times character `c` appears in string `s`.
fn count_char(_s: &str, _c: char) -> usize {
    // TODO: iterate over s.chars() and count matches
    todo!()
}

/// If the string is longer than max_len bytes, truncate it to max_len.
/// Must truncate at a valid UTF-8 boundary.
fn truncate_to(_s: &mut String, _max_len: usize) {
    // TODO: if s.len() > max_len, use s.truncate(max_len)
    // Note: for simplicity, assume max_len falls on a char boundary.
    // In production code, you'd check with s.is_char_boundary(max_len).
    todo!()
}

// --- Tests ---

run_tests! {
    "Borrowing",

    "string_length: basic string" => {
        let s = String::from("hello");
        assert_eq!(string_length(&s), 5);
        // s is still valid -- we only borrowed it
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
