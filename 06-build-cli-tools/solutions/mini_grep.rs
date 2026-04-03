//! # Kata: Mini grep -- Solutions
//!
//! Core logic of the Unix `grep` tool: pattern matching and line filtering.
//!
//! Run:  cargo run --bin sol-mini-grep -p kata-06-build-cli-tools

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────

fn grep(pattern: &str, text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains(pattern))
        .map(String::from)
        .collect()
}

// ── Function 2 ──────────────────────────────────────────────────────────────

fn grep_case_insensitive(pattern: &str, text: &str) -> Vec<String> {
    let pattern_lower = pattern.to_lowercase();
    text.lines()
        .filter(|line| line.to_lowercase().contains(&pattern_lower))
        .map(String::from)
        .collect()
}

// ── Function 3 ──────────────────────────────────────────────────────────────

fn grep_with_line_numbers(pattern: &str, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.contains(pattern))
        .map(|(i, line)| format!("{}:{}", i + 1, line))
        .collect()
}

// ── Function 4 ──────────────────────────────────────────────────────────────

fn grep_count(pattern: &str, text: &str) -> usize {
    text.lines().filter(|line| line.contains(pattern)).count()
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06b: Mini grep (Solutions)",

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
