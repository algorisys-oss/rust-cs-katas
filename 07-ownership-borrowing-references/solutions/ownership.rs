/// # Ownership Kata -- Solution
///
/// Demonstrates Rust's ownership model: moves, Copy types, Clone, and
/// ownership transfer patterns.

use kata_harness::run_tests;

/// Take ownership of a String and return its length.
fn take_ownership(s: String) -> usize {
    s.len()
}

/// Create a new String and return it, transferring ownership to the caller.
fn give_ownership() -> String {
    String::from("hello from give_ownership")
}

/// Take ownership of a String, append " (modified)" to it, and return it.
fn take_and_give_back(mut s: String) -> String {
    s.push_str(" (modified)");
    s
}

/// Clone the input String, append " (cloned)" to the clone, and return it.
fn clone_and_modify(s: &String) -> String {
    let mut cloned = s.clone();
    cloned.push_str(" (cloned)");
    cloned
}

/// Add two i32 values and return the result.
fn sum_of_copies(a: i32, b: i32) -> i32 {
    a + b
}

/// Create two Strings and return them as a tuple.
fn ownership_transfer() -> (String, String) {
    (String::from("first"), String::from("second"))
}

run_tests! {
    "Ownership",

    "take_ownership: consumes string, returns length" => {
        let s = String::from("hello");
        assert_eq!(take_ownership(s), 5);
    },

    "take_ownership: empty string has length 0" => {
        assert_eq!(take_ownership(String::new()), 0);
    },

    "give_ownership: returns a new String" => {
        let s = give_ownership();
        assert_eq!(s, "hello from give_ownership");
    },

    "give_ownership: caller owns the returned String" => {
        let s = give_ownership();
        assert!(s.len() > 0);
        assert!(s.contains("give_ownership"));
    },

    "take_and_give_back: modifies and returns" => {
        let s = String::from("original");
        let s2 = take_and_give_back(s);
        assert_eq!(s2, "original (modified)");
    },

    "take_and_give_back: works with empty string" => {
        let s = take_and_give_back(String::new());
        assert_eq!(s, " (modified)");
    },

    "clone_and_modify: original is unchanged" => {
        let original = String::from("data");
        let cloned = clone_and_modify(&original);
        assert_eq!(original, "data");
        assert_eq!(cloned, "data (cloned)");
    },

    "clone_and_modify: creates independent copy" => {
        let original = String::from("test");
        let cloned = clone_and_modify(&original);
        assert_ne!(original, cloned);
        assert!(cloned.ends_with("(cloned)"));
    },

    "sum_of_copies: i32 is Copy, both values remain valid" => {
        let a = 10;
        let b = 20;
        let result = sum_of_copies(a, b);
        assert_eq!(result, 30);
        assert_eq!(a, 10);
        assert_eq!(b, 20);
    },

    "sum_of_copies: works with negative numbers" => {
        assert_eq!(sum_of_copies(-5, 15), 10);
    },

    "ownership_transfer: returns two Strings" => {
        let (a, b) = ownership_transfer();
        assert_eq!(a, "first");
        assert_eq!(b, "second");
    },

    "ownership_transfer: caller owns both Strings" => {
        let (mut a, mut b) = ownership_transfer();
        a.push_str("!");
        b.push_str("!");
        assert_eq!(a, "first!");
        assert_eq!(b, "second!");
    },
}
