//! # Kata: Mini wc -- Solutions
//!
//! Core logic of the Unix `wc` tool: counting lines, words, chars, bytes.
//!
//! Run:  cargo run --bin sol-mini-wc -p kata-06-build-cli-tools

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────

fn count_lines(text: &str) -> usize {
    text.matches('\n').count()
}

// ── Function 2 ──────────────────────────────────────────────────────────────

fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

// ── Function 3 ──────────────────────────────────────────────────────────────

fn count_chars(text: &str) -> usize {
    text.chars().count()
}

// ── Function 4 ──────────────────────────────────────────────────────────────

fn count_bytes(text: &str) -> usize {
    text.len()
}

// ── Function 5 ──────────────────────────────────────────────────────────────

fn wc_format(lines: usize, words: usize, chars: usize) -> String {
    format!("{:>8}{:>8}{:>8}", lines, words, chars)
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06a: Mini wc (Solutions)",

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
