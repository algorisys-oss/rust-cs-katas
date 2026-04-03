//! # Kata: Mini uniq -- Solutions
//!
//! Core logic of the Unix `uniq` tool: adjacent dedup, counting, filtering.
//!
//! Run:  cargo run --bin sol-mini-uniq -p kata-06-build-cli-tools

use kata_harness::run_tests;

// ── Function 1 ──────────────────────────────────────────────────────────────

fn uniq(lines: &[&str]) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }

    let mut result = vec![lines[0].to_string()];
    for window in lines.windows(2) {
        if window[0] != window[1] {
            result.push(window[1].to_string());
        }
    }
    result
}

// ── Function 2 ──────────────────────────────────────────────────────────────

fn uniq_count(lines: &[&str]) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut count = 1usize;
    let mut current = lines[0];

    for &line in &lines[1..] {
        if line == current {
            count += 1;
        } else {
            result.push(format!("{:>4} {}", count, current));
            current = line;
            count = 1;
        }
    }
    result.push(format!("{:>4} {}", count, current));
    result
}

// ── Function 3 ──────────────────────────────────────────────────────────────

fn uniq_duplicates_only(lines: &[&str]) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut count = 1usize;
    let mut current = lines[0];

    for &line in &lines[1..] {
        if line == current {
            count += 1;
        } else {
            if count > 1 {
                result.push(current.to_string());
            }
            current = line;
            count = 1;
        }
    }
    if count > 1 {
        result.push(current.to_string());
    }
    result
}

// ── Tests ───────────────────────────────────────────────────────────────────

run_tests! {
    "Kata 06d: Mini uniq (Solutions)",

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
