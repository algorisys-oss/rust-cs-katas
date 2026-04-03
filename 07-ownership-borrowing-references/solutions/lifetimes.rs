/// # Lifetimes Kata -- Solution
///
/// Demonstrates lifetime annotations and struct lifetimes.

use kata_harness::run_tests;

/// Return the longer of two string slices.
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Return everything before the first '.' in the text.
fn first_sentence<'a>(text: &'a str) -> &'a str {
    match text.find('.') {
        Some(idx) => &text[..idx],
        None => text,
    }
}

/// Print the announcement, then return data unchanged.
fn announce_and_return<'a>(announcement: &str, data: &'a str) -> &'a str {
    println!("{}", announcement);
    data
}

/// A struct that holds a borrowed string slice.
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    /// Create a new Excerpt from a string slice.
    fn new(text: &'a str) -> Self {
        Excerpt { text }
    }

    /// Return the length of the excerpt's text.
    fn len(&self) -> usize {
        self.text.len()
    }

    /// Return the borrowed text.
    fn as_str(&self) -> &'a str {
        self.text
    }
}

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
        assert_eq!(excerpt.as_str(), "Rust is great");
        assert_eq!(text, "Rust is great");
    },

    "Multiple excerpts from same source" => {
        let source = "The quick brown fox jumps";
        let e1 = Excerpt::new(&source[..9]);
        let e2 = Excerpt::new(&source[10..19]);
        assert_eq!(e1.as_str(), "The quick");
        assert_eq!(e2.as_str(), "brown fox");
        assert_eq!(e1.len() + e2.len(), 18);
    },
}
