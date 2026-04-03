/// # Lifetimes Kata
///
/// Practice lifetime annotations: telling the compiler how long references are valid.
///
/// ## Functions to implement:
/// - `longer<'a>(a: &'a str, b: &'a str) -> &'a str` -- return the longer string
/// - `first_sentence<'a>(text: &'a str) -> &'a str` -- return text before first '.'
/// - `announce_and_return<'a>(announcement: &str, data: &'a str) -> &'a str` -- independent lifetimes
/// - `Excerpt<'a>` struct with `new`, `len`, and `as_str` methods
///
/// ## Key concepts:
/// - Every reference has a lifetime -- how long the data it points to is valid
/// - Usually the compiler infers lifetimes (lifetime elision rules)
/// - When it can't infer, you annotate: `<'a>` describes relationships
/// - Lifetime annotations do NOT change how long values live
/// - They describe to the compiler which inputs a returned reference borrows from
/// - Struct lifetimes: if a struct holds a reference, it needs a lifetime parameter
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Implement these functions ---

/// Return the longer of two string slices.
/// Both inputs and the output share lifetime 'a, meaning the returned
/// reference is valid as long as BOTH inputs are valid.
fn longer<'a>(_a: &'a str, _b: &'a str) -> &'a str {
    // TODO: compare lengths and return the longer one
    // If equal, return a
    todo!()
}

/// Return everything before the first '.' in the text.
/// If there is no '.', return the entire text.
/// The returned &str borrows from the input text.
fn first_sentence<'a>(_text: &'a str) -> &'a str {
    // TODO: find the index of '.' and return &text[..index]
    // If no '.', return text
    todo!()
}

/// Print the announcement, then return data unchanged.
/// This demonstrates that `announcement` and `data` can have DIFFERENT
/// lifetimes. Only `data`'s lifetime matters for the return value.
///
/// Note: `announcement` has its own anonymous lifetime (elided).
/// Only `data` needs the explicit lifetime 'a because we return it.
fn announce_and_return<'a>(_announcement: &str, _data: &'a str) -> &'a str {
    // TODO: print the announcement with println!, then return data
    todo!()
}

/// A struct that holds a borrowed string slice.
/// The lifetime parameter 'a means: "this Excerpt cannot outlive the
/// string it borrows from."
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    /// Create a new Excerpt from a string slice.
    fn new(_text: &'a str) -> Self {
        // TODO: create and return an Excerpt with the given text
        todo!()
    }

    /// Return the length of the excerpt's text.
    fn len(&self) -> usize {
        // TODO: return the length of self.text
        todo!()
    }

    /// Return the borrowed text.
    /// Note: the return type borrows from the SAME source as self.text,
    /// so it shares the lifetime 'a.
    fn as_str(&self) -> &'a str {
        // TODO: return self.text
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Lifetimes",

    "longer: returns the longer string" => {
        assert_eq!(longer("short", "much longer"), "much longer");
    },

    "longer: equal length returns first" => {
        assert_eq!(longer("abc", "xyz"), "abc");
    },

    "first_sentence: extracts before period" => {
        assert_eq!(first_sentence("Hello world. More text."), "Hello world");
    },

    "first_sentence: no period returns all" => {
        assert_eq!(first_sentence("No period here"), "No period here");
    },

    "first_sentence: period at start" => {
        assert_eq!(first_sentence(".starts with dot"), "");
    },

    "announce_and_return: returns data unchanged" => {
        let data = "important data";
        let result = announce_and_return("Starting process...", data);
        assert_eq!(result, "important data");
    },

    "Excerpt::new and as_str" => {
        let novel = String::from("Call me Ishmael. Some years ago...");
        let excerpt = Excerpt::new(&novel[..16]);
        assert_eq!(excerpt.as_str(), "Call me Ishmael.");
    },

    "Excerpt::len" => {
        let text = "Hello, world!";
        let excerpt = Excerpt::new(text);
        assert_eq!(excerpt.len(), 13);
    },

    "Excerpt borrows from source" => {
        let text = String::from("Rust is great");
        let excerpt = Excerpt::new(&text);
        // excerpt borrows from text -- both are valid here
        assert_eq!(excerpt.as_str(), "Rust is great");
        assert_eq!(text, "Rust is great");  // text still usable
    },

    "Multiple excerpts from same source" => {
        let source = "The quick brown fox jumps";
        let e1 = Excerpt::new(&source[..9]);    // "The quick"
        let e2 = Excerpt::new(&source[10..19]);  // "brown fox"
        assert_eq!(e1.as_str(), "The quick");
        assert_eq!(e2.as_str(), "brown fox");
        assert_eq!(e1.len() + e2.len(), 18);
    },
}
