//! # Kata: Mini wc
//!
//! Implement the core logic of the Unix `wc` (word count) tool.
//! The real `wc` counts lines, words, characters, and bytes in text.
//! You implement the counting functions as pure functions -- no I/O needed.
//!
//! Functions to implement:
//! - count_lines: count the number of lines (newline characters)
//! - count_words: count whitespace-separated words
//! - count_chars: count Unicode characters
//! - count_bytes: count raw bytes (different from chars for multi-byte UTF-8)
//! - wc_format: format counts like wc output: "  {lines}  {words}  {chars}"
//!
//! Run:  cargo run --bin ex-mini-wc -p kata-06-build-cli-tools
//! Tests: 12

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
/// Count the number of newline characters in `text`.
///
/// This matches `wc -l` behavior: it counts newline characters, not "lines"
/// as a human would think of them.
///
/// Examples:
///   count_lines("hello\nworld\n") => 2
///   count_lines("no newline")     => 0
///   count_lines("")               => 0
///
// TODO: Count the '\n' characters in `text`.
//       Hint: text.chars().filter(...).count() or text.matches('\n').count()

fn count_lines(text: &str) -> usize {
    todo!()
}

// ── Function 2 ──────────────────────────────────────────────────────────────
/// Count the number of whitespace-separated words in `text`.
///
/// A "word" is any contiguous sequence of non-whitespace characters.
/// This matches `wc -w` behavior.
///
/// Examples:
///   count_words("hello world")       => 2
///   count_words("  spaced   out  ")  => 2
///   count_words("")                  => 0
///
// TODO: Split `text` on whitespace and count non-empty segments.
//       Hint: text.split_whitespace().count()

fn count_words(text: &str) -> usize {
    todo!()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
/// Count the number of Unicode characters in `text`.
///
/// This matches `wc -m` behavior. Note that one character may be
/// multiple bytes in UTF-8 (e.g., 'e' with accent = 2 bytes, emoji = 4 bytes).
///
/// Examples:
///   count_chars("hello")  => 5
///   count_chars("cafe\u{0301}") => 5   (4 letters + combining accent)
///   count_chars("")       => 0
///
// TODO: Count Unicode scalar values with text.chars().count()

fn count_chars(text: &str) -> usize {
    todo!()
}

// ── Function 4 ──────────────────────────────────────────────────────────────
/// Count the number of bytes in `text`.
///
/// This matches `wc -c` behavior. For ASCII text, bytes == chars.
/// For UTF-8 multi-byte characters, bytes > chars.
///
/// Examples:
///   count_bytes("hello") => 5
///   count_bytes("cafe\u{0301}") => 6   (4 ASCII bytes + 2-byte combining accent)
///   count_bytes("")      => 0
///
// TODO: Return the byte length with text.len()

fn count_bytes(text: &str) -> usize {
    todo!()
}

// ── Function 5 ──────────────────────────────────────────────────────────────
/// Format line, word, and char counts in wc-style output.
///
/// The format is: "{lines:>8}{words:>8}{chars:>8}"
/// (each field is right-aligned in an 8-character column)
///
/// Examples:
///   wc_format(10, 50, 300) => "      10      50     300"
///   wc_format(0, 0, 0)     => "       0       0       0"
///
// TODO: Use format!() with right-alignment: {:>8}

fn wc_format(lines: usize, words: usize, chars: usize) -> String {
    todo!()
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06a: Mini wc",

    "count_lines: two newlines" => {
        assert_eq!(count_lines("hello\nworld\n"), 2);
    },
    "count_lines: no newline" => {
        assert_eq!(count_lines("no newline"), 0);
    },
    "count_lines: empty string" => {
        assert_eq!(count_lines(""), 0);
    },
    "count_words: simple sentence" => {
        assert_eq!(count_words("hello world"), 2);
    },
    "count_words: extra whitespace" => {
        assert_eq!(count_words("  spaced   out  "), 2);
    },
    "count_words: empty string" => {
        assert_eq!(count_words(""), 0);
    },
    "count_chars: ASCII" => {
        assert_eq!(count_chars("hello"), 5);
    },
    "count_chars: with combining accent" => {
        assert_eq!(count_chars("cafe\u{0301}"), 5);
    },
    "count_bytes: ASCII" => {
        assert_eq!(count_bytes("hello"), 5);
    },
    "count_bytes: multi-byte UTF-8" => {
        assert_eq!(count_bytes("cafe\u{0301}"), 6);
    },
    "wc_format: typical counts" => {
        assert_eq!(wc_format(10, 50, 300), "      10      50     300");
    },
    "wc_format: zeros" => {
        assert_eq!(wc_format(0, 0, 0), "       0       0       0");
    },
}
