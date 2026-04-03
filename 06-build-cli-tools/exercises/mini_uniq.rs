//! # Kata: Mini uniq
//!
//! Implement the core logic of the Unix `uniq` tool.
//! The real `uniq` filters out adjacent duplicate lines. It does NOT
//! remove all duplicates -- only consecutive ones. That is why you
//! typically `sort | uniq` in a pipeline.
//!
//! Functions to implement:
//! - uniq: remove adjacent duplicate lines
//! - uniq_count: prefix each line with its count of consecutive occurrences
//! - uniq_duplicates_only: only show lines that appeared more than once
//!
//! Run:  cargo run --bin ex-mini-uniq -p kata-06-build-cli-tools
//! Tests: 10

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
/// Remove adjacent duplicate lines.
///
/// Only consecutive duplicates are removed -- if the same line appears
/// later after a different line, it is kept.
///
/// Examples:
///   uniq(&["a", "a", "b", "b", "a"]) => ["a", "b", "a"]
///   uniq(&["x", "y", "z"])           => ["x", "y", "z"]
///   uniq(&[])                         => []
///
// TODO: Iterate through lines, only keeping a line if it differs
//       from the previous one.
//       Hint: Use .windows(2) or track the previous line manually,
//       or use .dedup() on a Vec (but that mutates in place).

fn uniq(lines: &[&str]) -> Vec<String> {
    todo!()
}

// ── Function 2 ──────────────────────────────────────────────────────────────
/// Prefix each unique line with the count of consecutive occurrences.
///
/// Format: "{count:>4} {line}" (count right-aligned in 4 chars, then space, then line)
///
/// This matches `uniq -c` behavior.
///
/// Examples:
///   uniq_count(&["a", "a", "b", "a", "a", "a"])
///     => ["   2 a", "   1 b", "   3 a"]
///
// TODO: Group consecutive identical lines and count each group.
//       Hint: iterate with a counter, emit when the line changes.

fn uniq_count(lines: &[&str]) -> Vec<String> {
    todo!()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
/// Only show lines that had adjacent duplicates (appeared consecutively
/// more than once).
///
/// This matches `uniq -d` behavior.
///
/// Examples:
///   uniq_duplicates_only(&["a", "a", "b", "c", "c"])
///     => ["a", "c"]
///   uniq_duplicates_only(&["x", "y", "z"])
///     => []
///
// TODO: Group consecutive identical lines, only keep groups with count > 1.

fn uniq_duplicates_only(lines: &[&str]) -> Vec<String> {
    todo!()
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06d: Mini uniq",

    "uniq: removes adjacent duplicates" => {
        assert_eq!(
            uniq(&["a", "a", "b", "b", "a"]),
            vec!["a", "b", "a"]
        );
    },
    "uniq: no duplicates" => {
        assert_eq!(
            uniq(&["x", "y", "z"]),
            vec!["x", "y", "z"]
        );
    },
    "uniq: all same" => {
        assert_eq!(uniq(&["a", "a", "a"]), vec!["a"]);
    },
    "uniq: empty input" => {
        let empty: &[&str] = &[];
        assert_eq!(uniq(empty), Vec::<String>::new());
    },
    "uniq_count: counts consecutive runs" => {
        assert_eq!(
            uniq_count(&["a", "a", "b", "a", "a", "a"]),
            vec!["   2 a", "   1 b", "   3 a"]
        );
    },
    "uniq_count: single occurrences" => {
        assert_eq!(
            uniq_count(&["x", "y", "z"]),
            vec!["   1 x", "   1 y", "   1 z"]
        );
    },
    "uniq_count: empty input" => {
        let empty: &[&str] = &[];
        assert_eq!(uniq_count(empty), Vec::<String>::new());
    },
    "uniq_duplicates_only: shows only duplicated lines" => {
        assert_eq!(
            uniq_duplicates_only(&["a", "a", "b", "c", "c"]),
            vec!["a", "c"]
        );
    },
    "uniq_duplicates_only: no duplicates returns empty" => {
        assert_eq!(
            uniq_duplicates_only(&["x", "y", "z"]),
            Vec::<String>::new()
        );
    },
    "uniq_duplicates_only: all duplicates" => {
        assert_eq!(
            uniq_duplicates_only(&["a", "a", "b", "b"]),
            vec!["a", "b"]
        );
    },
}
