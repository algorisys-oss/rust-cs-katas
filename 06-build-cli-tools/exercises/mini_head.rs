//! # Kata: Mini head
//!
//! Implement the core logic of the Unix `head` and `tail` tools.
//! `head` shows the first N lines of input, `tail` shows the last N lines.
//! You also implement a byte-based version of head.
//!
//! Functions to implement:
//! - head_lines: return the first N lines
//! - head_bytes: return the first N bytes (as a valid UTF-8 string)
//! - tail_lines: return the last N lines
//!
//! Run:  cargo run --bin ex-mini-head -p kata-06-build-cli-tools
//! Tests: 10

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
/// Return the first `n` lines of `text`, joined with newlines.
///
/// If `text` has fewer than `n` lines, return all lines.
/// The result should NOT have a trailing newline.
///
/// Examples:
///   head_lines("one\ntwo\nthree\nfour", 2) => "one\ntwo"
///   head_lines("one\ntwo", 5)               => "one\ntwo"
///   head_lines("", 3)                        => ""
///
// TODO: Split into lines, take the first `n`, and join with "\n".
//       Hint: text.lines().take(n).collect::<Vec<_>>().join("\n")

fn head_lines(text: &str, n: usize) -> String {
    todo!()
}

// ── Function 2 ──────────────────────────────────────────────────────────────
/// Return the first `n` bytes of `text` as a String.
///
/// If `n` falls in the middle of a multi-byte UTF-8 character, truncate
/// to the last valid character boundary before `n`.
/// If `text` has fewer than `n` bytes, return the entire text.
///
/// Examples:
///   head_bytes("hello world", 5) => "hello"
///   head_bytes("hi", 10)         => "hi"
///   head_bytes("", 5)            => ""
///
// TODO: Clamp `n` to text.len(), find the valid UTF-8 boundary,
//       and return the slice.
//       Hint: Use text.floor_char_boundary(n) on nightly, or iterate
//       chars to find the right cutoff. For simplicity, if all input
//       is ASCII, &text[..n.min(text.len())] works.

fn head_bytes(text: &str, n: usize) -> String {
    todo!()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
/// Return the last `n` lines of `text`, joined with newlines.
///
/// If `text` has fewer than `n` lines, return all lines.
/// The result should NOT have a trailing newline.
///
/// Examples:
///   tail_lines("one\ntwo\nthree\nfour", 2) => "three\nfour"
///   tail_lines("one\ntwo", 5)               => "one\ntwo"
///   tail_lines("", 3)                        => ""
///
// TODO: Collect all lines, then take the last `n`.
//       Hint: let lines: Vec<&str> = text.lines().collect();
//             lines[lines.len().saturating_sub(n)..].join("\n")

fn tail_lines(text: &str, n: usize) -> String {
    todo!()
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06c: Mini head",

    "head_lines: first 2 of 4" => {
        assert_eq!(head_lines("one\ntwo\nthree\nfour", 2), "one\ntwo");
    },
    "head_lines: request more than available" => {
        assert_eq!(head_lines("one\ntwo", 5), "one\ntwo");
    },
    "head_lines: empty string" => {
        assert_eq!(head_lines("", 3), "");
    },
    "head_lines: n is zero" => {
        assert_eq!(head_lines("one\ntwo\nthree", 0), "");
    },
    "head_bytes: first 5 bytes" => {
        assert_eq!(head_bytes("hello world", 5), "hello");
    },
    "head_bytes: request more than available" => {
        assert_eq!(head_bytes("hi", 10), "hi");
    },
    "head_bytes: empty string" => {
        assert_eq!(head_bytes("", 5), "");
    },
    "tail_lines: last 2 of 4" => {
        assert_eq!(tail_lines("one\ntwo\nthree\nfour", 2), "three\nfour");
    },
    "tail_lines: request more than available" => {
        assert_eq!(tail_lines("one\ntwo", 5), "one\ntwo");
    },
    "tail_lines: empty string" => {
        assert_eq!(tail_lines("", 3), "");
    },
}
