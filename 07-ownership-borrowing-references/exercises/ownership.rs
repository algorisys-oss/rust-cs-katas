/// # Ownership Kata
///
/// Practice Rust's ownership model: moves, Copy types, Clone, and ownership
/// transfer patterns.
///
/// ## Functions to implement:
/// - `take_ownership(s: String) -> usize` -- consume a String, return its length
/// - `give_ownership() -> String` -- create and return a new String
/// - `take_and_give_back(s: String) -> String` -- take ownership, modify, return
/// - `clone_and_modify(s: &String) -> String` -- clone the input, modify the clone
/// - `sum_of_copies(a: i32, b: i32) -> i32` -- demonstrate that i32 is Copy
/// - `ownership_transfer() -> (String, String)` -- create two strings, return as tuple
///
/// ## Key concepts:
/// - Assignment of heap types (String, Vec) MOVES ownership
/// - After a move, the original variable is invalid
/// - Copy types (i32, bool, f64) are bitwise copied, not moved
/// - Clone creates an explicit deep copy of heap data
/// - Functions can take and return ownership
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Implement these functions ---

/// Take ownership of a String and return its length.
/// After this function is called, the caller no longer owns the String.
fn take_ownership(_s: String) -> usize {
    // TODO: return the length of the string
    // The String will be dropped at the end of this function.
    todo!()
}

/// Create a new String and return it, transferring ownership to the caller.
fn give_ownership() -> String {
    // TODO: create a String with the value "hello from give_ownership" and return it
    todo!()
}

/// Take ownership of a String, append " (modified)" to it, and return it.
/// This demonstrates the take-modify-return pattern.
fn take_and_give_back(_s: String) -> String {
    // TODO: push the string " (modified)" onto s and return it
    // Hint: you'll need s to be mutable -- adjust the parameter
    todo!()
}

/// Clone the input String, append " (cloned)" to the clone, and return it.
/// The original String is only borrowed, not consumed.
fn clone_and_modify(_s: &String) -> String {
    // TODO: clone s, push " (cloned)" onto the clone, return it
    todo!()
}

/// Add two i32 values and return the result.
/// This demonstrates that i32 implements Copy -- both a and b remain valid
/// in the caller after being passed to this function.
fn sum_of_copies(_a: i32, _b: i32) -> i32 {
    // TODO: return a + b
    todo!()
}

/// Create two Strings and return them as a tuple, transferring ownership
/// of both to the caller.
fn ownership_transfer() -> (String, String) {
    // TODO: create "first" and "second" Strings, return them as (String, String)
    todo!()
}

// --- Tests ---

run_tests! {
    "Ownership",

    "take_ownership: consumes string, returns length" => {
        let s = String::from("hello");
        assert_eq!(take_ownership(s), 5);
        // Note: s is no longer valid here -- it was moved into take_ownership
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
        // We can use s freely because we own it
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
        assert_eq!(original, "data");           // original untouched
        assert_eq!(cloned, "data (cloned)");    // clone was modified
    },

    "clone_and_modify: creates independent copy" => {
        let original = String::from("test");
        let cloned = clone_and_modify(&original);
        // They are different Strings in memory
        assert_ne!(original, cloned);
        assert!(cloned.ends_with("(cloned)"));
    },

    "sum_of_copies: i32 is Copy, both values remain valid" => {
        let a = 10;
        let b = 20;
        let result = sum_of_copies(a, b);
        assert_eq!(result, 30);
        // a and b are still valid because i32 is Copy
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
        // We own them, so we can mutate them
        a.push_str("!");
        b.push_str("!");
        assert_eq!(a, "first!");
        assert_eq!(b, "second!");
    },
}
