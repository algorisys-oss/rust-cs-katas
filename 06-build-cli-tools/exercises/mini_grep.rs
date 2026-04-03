//! # Kata: Mini grep
//!
//! Implement the core logic of the Unix `grep` tool.
//! The real `grep` searches for patterns in text and returns matching lines.
//! You implement the search functions as pure functions -- no I/O needed.
//!
//! Functions to implement:
//! - grep: return lines containing the pattern
//! - grep_case_insensitive: case-insensitive search
//! - grep_with_line_numbers: prefix matches with "N:line"
//! - grep_count: count matching lines
//!
//! Run:  cargo run --bin ex-mini-grep -p kata-06-build-cli-tools
//! Tests: 12

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────
/// Return all lines in `text` that contain `pattern` (case-sensitive).
///
/// Examples:
///   grep("error", "no error here\nall good\nerror again")
///     => vec!["no error here", "error again"]
///
// TODO: Split text into lines, filter those containing the pattern,
//       collect into a Vec<String>.
//       Hint: text.lines().filter(|line| line.contains(pattern))

fn grep(pattern: &str, text: &str) -> Vec<String> {
    todo!()
}

// ── Function 2 ──────────────────────────────────────────────────────────────
/// Return all lines in `text` that contain `pattern`, ignoring case.
///
/// Examples:
///   grep_case_insensitive("ERROR", "no error here\nall good")
///     => vec!["no error here"]
///
// TODO: Convert both line and pattern to lowercase before comparing.
//       Hint: line.to_lowercase().contains(&pattern.to_lowercase())

fn grep_case_insensitive(pattern: &str, text: &str) -> Vec<String> {
    todo!()
}

// ── Function 3 ──────────────────────────────────────────────────────────────
/// Return matching lines prefixed with their 1-based line number.
///
/// Format: "{line_number}:{line_content}"
///
/// Examples:
///   grep_with_line_numbers("rust", "I love rust\nand C\nrust rocks")
///     => vec!["1:I love rust", "3:rust rocks"]
///
// TODO: Use .enumerate() on lines, filter, format with line numbers.
//       Remember: enumerate is 0-based, but line numbers should be 1-based.

fn grep_with_line_numbers(pattern: &str, text: &str) -> Vec<String> {
    todo!()
}

// ── Function 4 ──────────────────────────────────────────────────────────────
/// Count the number of lines in `text` that contain `pattern`.
///
/// This is equivalent to `grep -c pattern`.
///
/// Examples:
///   grep_count("the", "the cat\nsat on\nthe mat") => 2
///
// TODO: Filter and count. Hint: text.lines().filter(...).count()

fn grep_count(pattern: &str, text: &str) -> usize {
    todo!()
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06b: Mini grep",

    "grep: finds matching lines" => {
        let text = "hello world\ngoodbye world\nhello rust";
        let result = grep("hello", text);
        assert_eq!(result, vec!["hello world", "hello rust"]);
    },
    "grep: no matches returns empty" => {
        let text = "hello world\ngoodbye world";
        let result = grep("rust", text);
        assert!(result.is_empty());
    },
    "grep: empty pattern matches all lines" => {
        let text = "one\ntwo\nthree";
        let result = grep("", text);
        assert_eq!(result.len(), 3);
    },
    "grep_case_insensitive: matches regardless of case" => {
        let text = "Hello World\nGOODBYE WORLD\nhello rust";
        let result = grep_case_insensitive("hello", text);
        assert_eq!(result, vec!["Hello World", "hello rust"]);
    },
    "grep_case_insensitive: uppercase pattern" => {
        let text = "error on line 5\nERROR on line 10\nwarning";
        let result = grep_case_insensitive("ERROR", text);
        assert_eq!(result, vec!["error on line 5", "ERROR on line 10"]);
    },
    "grep_case_insensitive: no matches" => {
        let text = "hello\nworld";
        let result = grep_case_insensitive("xyz", text);
        assert!(result.is_empty());
    },
    "grep_with_line_numbers: correct numbering" => {
        let text = "I love rust\nand C\nrust rocks";
        let result = grep_with_line_numbers("rust", text);
        assert_eq!(result, vec!["1:I love rust", "3:rust rocks"]);
    },
    "grep_with_line_numbers: single match" => {
        let text = "alpha\nbeta\ngamma";
        let result = grep_with_line_numbers("beta", text);
        assert_eq!(result, vec!["2:beta"]);
    },
    "grep_with_line_numbers: no matches" => {
        let text = "alpha\nbeta\ngamma";
        let result = grep_with_line_numbers("delta", text);
        assert!(result.is_empty());
    },
    "grep_count: counts matches" => {
        let text = "the cat\nsat on\nthe mat";
        assert_eq!(grep_count("the", text), 2);
    },
    "grep_count: zero matches" => {
        let text = "hello\nworld";
        assert_eq!(grep_count("xyz", text), 0);
    },
    "grep_count: all lines match" => {
        let text = "aaa\naab\naac";
        assert_eq!(grep_count("aa", text), 3);
    },
}
