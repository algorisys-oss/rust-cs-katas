//! # Kata: Mini head -- Solutions
//!
//! Core logic of `head` and `tail`: slicing text by lines and bytes.
//!
//! Run:  cargo run --bin sol-mini-head -p kata-06-build-cli-tools

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────

fn head_lines(text: &str, n: usize) -> String {
    text.lines()
        .take(n)
        .collect::<Vec<_>>()
        .join("\n")
}

// ── Function 2 ──────────────────────────────────────────────────────────────

fn head_bytes(text: &str, n: usize) -> String {
    let end = n.min(text.len());
    // Walk backwards from `end` to find a valid UTF-8 char boundary.
    // For ASCII input this is a no-op. For multi-byte chars it avoids
    // slicing in the middle of a character.
    let mut boundary = end;
    while boundary > 0 && !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    text[..boundary].to_string()
}

// ── Function 3 ──────────────────────────────────────────────────────────────

fn tail_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06c: Mini head (Solutions)",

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
